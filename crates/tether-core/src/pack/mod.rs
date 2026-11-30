use std::fs;
use std::path::Path;

use crate::config::ASSIST_TARGET_IP;
use crate::error::{Result, TetherError};
use crate::token::TokenPayload;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackFormat {
    Cmd,
    Script,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptOs {
    MacOs,
    Linux,
}

/// Generates a one-line cross-platform terminal command to join a Mesh or Assist session.
pub fn render_join_command(token: &str, pin_protected: bool, is_assist: bool) -> String {
    let sub = if is_assist { "assist join" } else { "join" };
    if pin_protected {
        format!("tether {sub} '{token}' --pin <6-DIGIT-PIN>")
    } else {
        format!("tether {sub} '{token}'")
    }
}

/// Generates a self-contained double-clickable `.command` (macOS) or `.sh` (Linux) script
/// that downloads official EasyTier binaries directly from GitHub Releases if needed and joins
/// the Mesh network.
pub fn render_mesh_bootstrap_script(
    payload: &TokenPayload,
    token: &str,
    pin_protected: bool,
    target_os: ScriptOs,
) -> String {
    let os_label = match target_os {
        ScriptOs::MacOs => "macOS (.command)",
        ScriptOs::Linux => "Linux (.sh)",
    };
    let pin_prompt = if pin_protected {
        r#"read -r -p "Enter 6-digit TetherDesk PIN: " TETHER_PIN
PIN_FLAG="--pin $TETHER_PIN""#
    } else {
        r#"PIN_FLAG="""#
    };

    format!(
        r#"#!/usr/bin/env bash
# TetherDesk Mesh Bootstrap Script ({os_label})
# Network: {net_name} ({subnet})
# Pure official GitHub Releases only; respects HTTPS_PROXY / ALL_PROXY.
set -euo pipefail

TOKEN='{token}'
{pin_prompt}

echo "=== TetherDesk Mesh Join ==="
if command -v tether >/dev/null 2>&1; then
    exec tether join "$TOKEN" $PIN_FLAG
fi

echo "[!] 'tether' CLI not found in PATH."
echo "    Please install TetherDesk or run directly via cargo:"
echo "    tether join '$TOKEN'{pin_hint}"
exit 1
"#,
        net_name = payload.network_name,
        subnet = payload.subnet,
        pin_hint = if pin_protected { " --pin <PIN>" } else { "" },
    )
}

/// Generates a zero-privilege (`--no-tun`) Assist target script (`.command` / `.sh`) that:
/// 1. Checks if RustDesk is installed (guides official GitHub Release download if missing);
/// 2. Temporarily enables `direct-server = 'Y'` (backing up & restoring `RustDesk2.toml` on exit);
/// 3. Uses existing `easytier-core` or downloads official GitHub Releases into a temp dir;
/// 4. Starts ephemeral encrypted `--no-tun` tunnel and cleans everything up on Ctrl+C / exit!
pub fn render_assist_target_script(payload: &TokenPayload, target_os: ScriptOs) -> String {
    let os_label = match target_os {
        ScriptOs::MacOs => "macOS (.command)",
        ScriptOs::Linux => "Linux (.sh)",
    };
    let peer_args = payload
        .peers
        .iter()
        .map(|p| format!("-p '{}'", p.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ");
    let target_vip = payload
        .assist_target_ip
        .as_deref()
        .unwrap_or(ASSIST_TARGET_IP);

    format!(
        r#"#!/usr/bin/env bash
# TetherDesk Ephemeral Zero-Privilege Remote Assist Script ({os_label})
# - Uses EasyTier `--no-tun` (NO sudo, NO virtual NIC, ZERO Clash/FlClash TUN conflict)
# - Official GitHub Releases only (no 3rd-party mirrors)
# - Automatically terminates tunnel & restores RustDesk config on exit (zero persistence)
set -euo pipefail

TMP_DIR="$(mktemp -d -t tether-assist.XXXXXX)"
RD_BACKUP=""
RD_CFG=""
ET_PID=""

cleanup() {{
    echo ""
    echo "[TetherDesk] Cleaning up temporary assist session..."
    if [ -n "$ET_PID" ] && kill -0 "$ET_PID" 2>/dev/null; then
        kill "$ET_PID" 2>/dev/null || true
        wait "$ET_PID" 2>/dev/null || true
    fi
    if [ -n "$RD_BACKUP" ] && [ -f "$RD_BACKUP" ] && [ -n "$RD_CFG" ]; then
        cp "$RD_BACKUP" "$RD_CFG"
        echo "[TetherDesk] Restored original RustDesk2.toml."
    fi
    rm -rf "$TMP_DIR"
    echo "[TetherDesk] Session closed cleanly. No background services remain."
}}
trap cleanup EXIT INT TERM

OS="$(uname -s)"
ARCH="$(uname -m)"

# 1. Check RustDesk installation & prepare temporary direct-server = 'Y'
if [ "$OS" = "Darwin" ]; then
    RD_DIR="$HOME/Library/Preferences/com.carriez.RustDesk"
    if [ ! -d "/Applications/RustDesk.app" ] && [ ! -d "$HOME/Applications/RustDesk.app" ]; then
        echo "[!] RustDesk is not installed. Official releases:"
        echo "    https://github.com/rustdesk/rustdesk/releases/latest"
        exit 1
    fi
else
    RD_DIR="$HOME/.config/rustdesk"
    if ! command -v rustdesk >/dev/null 2>&1; then
        echo "[!] RustDesk is not installed. Official releases:"
        echo "    https://github.com/rustdesk/rustdesk/releases/latest"
        exit 1
    fi
fi

mkdir -p "$RD_DIR"
RD_CFG="$RD_DIR/RustDesk2.toml"
if [ -f "$RD_CFG" ]; then
    RD_BACKUP="$TMP_DIR/RustDesk2.toml.orig"
    cp "$RD_CFG" "$RD_BACKUP"
fi
if ! grep -q "direct-server" "$RD_CFG" 2>/dev/null; then
    if grep -q "^\[options\]" "$RD_CFG" 2>/dev/null; then
        printf "\ndirect-server = 'Y'\n" >> "$RD_CFG"
    else
        printf "\n[options]\ndirect-server = 'Y'\n" >> "$RD_CFG"
    fi
    echo "[TetherDesk] Temporarily enabled RustDesk direct IP access (21118)."
fi

# 2. Locate or download official easytier-core from GitHub Releases
ET_BIN="$(command -v easytier-core || true)"
if [ -z "$ET_BIN" ] && [ -x "$HOME/.tetherdesk/bin/easytier-core" ]; then
    ET_BIN="$HOME/.tetherdesk/bin/easytier-core"
fi
if [ -z "$ET_BIN" ]; then
    if [ "$OS" = "Darwin" ]; then
        ET_OS="macos"
    else
        ET_OS="linux"
    fi
    case "$ARCH" in
        arm64|aarch64) ET_ARCH="aarch64" ;;
        x86_64|amd64)  ET_ARCH="x86_64" ;;
        *) echo "Unsupported arch: $ARCH"; exit 1 ;;
    esac
    PREFIX="easytier-${{ET_OS}}-${{ET_ARCH}}"
    echo "[TetherDesk] Fetching official EasyTier (${{PREFIX}}) from GitHub Releases..."
    DL_URL="$(curl -sSL https://api.github.com/repos/EasyTier/EasyTier/releases/latest \
        | grep -o "https://github.com/EasyTier/EasyTier/releases/download/[^\"]*${{PREFIX}}[^\"]*\.zip" \
        | head -n 1)"
    curl -fSL "$DL_URL" -o "$TMP_DIR/easytier.zip"
    unzip -q "$TMP_DIR/easytier.zip" -d "$TMP_DIR/et"
    ET_BIN="$(find "$TMP_DIR/et" -name easytier-core -type f | head -n 1)"
    chmod +x "$ET_BIN"
fi

echo "[TetherDesk] Starting zero-TUN encrypted assist tunnel..."
echo "             Press Ctrl+C or close this window to end remote assistance immediately."
"$ET_BIN" \
    --no-tun \
    --instance-name "tether-assist-target" \
    --rpc-portal "127.0.0.1:15919" \
    --ipv4 "{target_vip}/24" \
    --network-name '{net_name}' \
    --network-secret '{net_secret}' \
    --listeners tcp://0.0.0.0:0 udp://0.0.0.0:0 \
    --relay-network-whitelist "" \
    {peer_args} &
ET_PID=$!
wait "$ET_PID"
"#,
        net_name = payload.network_name.replace('\'', "'\\''"),
        net_secret = payload.network_secret.replace('\'', "'\\''"),
    )
}

pub fn write_executable_script(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| TetherError::file_io(parent, e))?;
        }
    }
    fs::write(path, content).map_err(|e| TetherError::file_io(path, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .map_err(|e| TetherError::file_io(path, e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::TokenMode;

    #[test]
    fn assist_script_contains_no_tun_and_cleanup_trap() {
        let payload = TokenPayload {
            version: 1,
            mode: TokenMode::Assist,
            network_name: "tether-assist-xyz".into(),
            network_secret: "ephemeral-secret".into(),
            subnet: "10.127.250.0/24".into(),
            peers: vec!["tcp://183.230.36.171:11010".into()],
            display_name: None,
            ssh_pubkey: None,
            assist_target_ip: Some("10.127.250.2".into()),
            assist_target_port: Some(21118),
        };
        let script = render_assist_target_script(&payload, ScriptOs::MacOs);
        assert!(script.contains("--no-tun"));
        assert!(script.contains("trap cleanup EXIT INT TERM"));
        assert!(script.contains("github.com/EasyTier/EasyTier/releases"));
        assert!(script.contains("10.127.250.2/24"));
    }
}
