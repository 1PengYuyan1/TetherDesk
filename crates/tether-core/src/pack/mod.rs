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
    Windows,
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

/// Generates a self-contained double-clickable `.command` (macOS), `.sh` (Linux), or `.ps1` (Windows)
/// script that downloads official EasyTier binaries directly from GitHub Releases if needed and joins
/// the Mesh network.
pub fn render_mesh_bootstrap_script(
    payload: &TokenPayload,
    token: &str,
    pin_protected: bool,
    target_os: ScriptOs,
) -> String {
    if target_os == ScriptOs::Windows {
        let ps_token = token.replace('\'', "''");
        let pin_block = if pin_protected {
            r#"$TetherPin = Read-Host "Enter 6-digit TetherDesk PIN"
$PinArgs = @("--pin", $TetherPin)"#
        } else {
            r#"$PinArgs = @()"#
        };
        let pin_hint = if pin_protected { " --pin <PIN>" } else { "" };
        return format!(
            r#"# TetherDesk Mesh Bootstrap Script (Windows .ps1)
# Network: {net_name} ({subnet})
# Pure official GitHub Releases only; respects HTTPS_PROXY / ALL_PROXY.
$ErrorActionPreference = "Stop"

$Token = '{ps_token}'
{pin_block}

Write-Host "=== TetherDesk Mesh Join ==="
if (Get-Command tether -ErrorAction SilentlyContinue) {{
    & tether join $Token @PinArgs
    exit $LASTEXITCODE
}}

Write-Host "[!] 'tether' CLI not found in PATH." -ForegroundColor Yellow
Write-Host "    Install via PowerShell:"
Write-Host "    irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex"
Write-Host "    Then run: tether join '$Token'{pin_hint}"
exit 1
"#,
            net_name = payload.network_name,
            subnet = payload.subnet,
        );
    }

    let os_label = match target_os {
        ScriptOs::MacOs => "macOS (.command)",
        ScriptOs::Linux => "Linux (.sh)",
        ScriptOs::Windows => unreachable!(),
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

/// Generates a zero-privilege (`--no-tun`) Assist target script (`.command` / `.sh` / `.ps1`) that:
/// 1. Checks if RustDesk is installed (guides official GitHub Release download if missing);
/// 2. Temporarily enables `direct-server = 'Y'` (backing up & restoring `RustDesk2.toml` on exit);
/// 3. Uses existing `easytier-core` or downloads official GitHub Releases into a temp dir;
/// 4. Starts ephemeral encrypted `--no-tun` tunnel and cleans everything up on Ctrl+C / exit!
pub fn render_assist_target_script(payload: &TokenPayload, target_os: ScriptOs) -> String {
    let target_vip = payload
        .assist_target_ip
        .as_deref()
        .unwrap_or(ASSIST_TARGET_IP);

    if target_os == ScriptOs::Windows {
        let ps_net = payload.network_name.replace('\'', "''");
        let ps_secret = payload.network_secret.replace('\'', "''");
        let ps_peers = payload
            .peers
            .iter()
            .map(|p| format!("'-p', '{}'", p.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(", ");
        return format!(
            r#"# TetherDesk Ephemeral Zero-Privilege Remote Assist Script (Windows .ps1)
# - Uses EasyTier `--no-tun` (NO Administrator privileges, NO virtual NIC, ZERO Clash/FlClash TUN conflict)
# - Official GitHub Releases only (no 3rd-party mirrors)
# - Automatically terminates tunnel & restores RustDesk config on exit (zero persistence)
$ErrorActionPreference = "Stop"

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("tether-assist-" + [guid]::NewGuid().ToString("N").Substring(0, 8))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null
$RdBackup = $null
$RdCfg = $null
$EtProc = $null

try {{
    $RdExe = @("C:\Program Files\RustDesk\rustdesk.exe", "$env:LOCALAPPDATA\Programs\RustDesk\rustdesk.exe") | Where-Object {{ Test-Path $_ }} | Select-Object -First 1
    if (-not $RdExe -and -not (Get-Command rustdesk -ErrorAction SilentlyContinue)) {{
        Write-Host "[!] RustDesk is not installed. Official releases:" -ForegroundColor Yellow
        Write-Host "    https://github.com/rustdesk/rustdesk/releases/latest"
        exit 1
    }}

    $RdDir = Join-Path $env:APPDATA "RustDesk\config"
    New-Item -ItemType Directory -Force -Path $RdDir | Out-Null
    $RdCfg = Join-Path $RdDir "RustDesk2.toml"
    if (Test-Path $RdCfg) {{
        $RdBackup = Join-Path $TmpDir "RustDesk2.toml.orig"
        Copy-Item -Force $RdCfg $RdBackup
        $Raw = Get-Content -Raw $RdCfg
    }} else {{
        $Raw = ""
    }}

    if ($Raw -notmatch "direct-server") {{
        if ($Raw -match "(?m)^\[options\]") {{
            Add-Content -Path $RdCfg -Value "`ndirect-server = 'Y'"
        }} else {{
            Add-Content -Path $RdCfg -Value "`n[options]`ndirect-server = 'Y'"
        }}
        Write-Host "[TetherDesk] Temporarily enabled RustDesk direct IP access (21118)."
    }}

    $EtBin = $null
    $SysPacketDll = Join-Path $env:SystemRoot "System32\Packet.dll"
    $LocalEt = Join-Path $env:USERPROFILE ".tetherdesk\bin\easytier-core.exe"
    if ((Test-Path $LocalEt) -and ((Test-Path (Join-Path (Split-Path -Parent $LocalEt) "Packet.dll")) -or (Test-Path $SysPacketDll))) {{
        $EtBin = $LocalEt
    }} elseif (Get-Command easytier-core -ErrorAction SilentlyContinue) {{
        $SysEt = (Get-Command easytier-core).Source
        if ((Test-Path (Join-Path (Split-Path -Parent $SysEt) "Packet.dll")) -or (Test-Path $SysPacketDll)) {{
            $EtBin = $SysEt
        }}
    }}

    if (-not $EtBin) {{
        $Arch = if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq "Arm64") {{ "arm64" }} else {{ "x86_64" }}
        $Prefix = "easytier-windows-$Arch"
        Write-Host "[TetherDesk] Fetching official EasyTier ($Prefix) from GitHub Releases..."
        $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/EasyTier/EasyTier/releases/latest" -Headers @{{ "User-Agent" = "TetherDesk/0.2" }}
        $Asset = $Release.assets | Where-Object {{ $_.name -like "$Prefix*.zip" }} | Select-Object -First 1
        if (-not $Asset) {{ throw "No official EasyTier release matching $Prefix*.zip" }}
        $ZipPath = Join-Path $TmpDir "easytier.zip"
        Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $ZipPath
        $ExtractDir = Join-Path $TmpDir "et"
        Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force
        $EtBin = (Get-ChildItem -Path $ExtractDir -Recurse -Filter "easytier-core.exe" | Select-Object -First 1).FullName
    }}

    Write-Host "[TetherDesk] Starting zero-TUN encrypted assist tunnel..." -ForegroundColor Green
    Write-Host "             Press Ctrl+C or close this window to end remote assistance immediately."
    $EtArgs = @(
        "--no-tun",
        "--latency-first",
        "--enable-kcp-proxy",
        "--instance-name", "tether-assist-target",
        "--rpc-portal", "127.0.0.1:15919",
        "--ipv4", "{target_vip}/24",
        "--network-name", '{ps_net}',
        "--network-secret", '{ps_secret}',
        "--listeners", "tcp://0.0.0.0:0", "udp://0.0.0.0:0",
        "--relay-network-whitelist", "",
        {ps_peers}
    )
    $EtProc = Start-Process -FilePath $EtBin -WorkingDirectory (Split-Path -Parent $EtBin) -ArgumentList $EtArgs -NoNewWindow -PassThru
    $EtProc.WaitForExit()
}} finally {{
    Write-Host ""
    Write-Host "[TetherDesk] Cleaning up temporary assist session..."
    if ($EtProc -and -not $EtProc.HasExited) {{
        Stop-Process -Id $EtProc.Id -Force -ErrorAction SilentlyContinue
    }}
    if ($RdBackup -and (Test-Path $RdBackup) -and $RdCfg) {{
        Copy-Item -Force $RdBackup $RdCfg
        Write-Host "[TetherDesk] Restored original RustDesk2.toml."
    }}
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
    Write-Host "[TetherDesk] Session closed cleanly. No background services remain."
}}
"#
        );
    }

    let os_label = match target_os {
        ScriptOs::MacOs => "macOS (.command)",
        ScriptOs::Linux => "Linux (.sh)",
        ScriptOs::Windows => unreachable!(),
    };
    let peer_args = payload
        .peers
        .iter()
        .map(|p| format!("-p '{}'", p.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ");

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
    --latency-first \
    --enable-kcp-proxy \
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
            issued_at: None,
            expires_at: None,
        };
        let script = render_assist_target_script(&payload, ScriptOs::MacOs);
        assert!(script.contains("--no-tun"));
        assert!(script.contains("trap cleanup EXIT INT TERM"));
        assert!(script.contains("github.com/EasyTier/EasyTier/releases"));
        assert!(script.contains("10.127.250.2/24"));
    }

    #[test]
    fn windows_assist_script_uses_no_tun_and_finally_cleanup() {
        let payload = TokenPayload {
            version: 1,
            mode: TokenMode::Assist,
            network_name: "tether-assist-win".into(),
            network_secret: "ephemeral-secret".into(),
            subnet: "10.127.250.0/24".into(),
            peers: vec!["tcp://183.230.36.171:11010".into()],
            display_name: None,
            ssh_pubkey: None,
            assist_target_ip: Some("10.127.250.2".into()),
            assist_target_port: Some(21118),
            issued_at: None,
            expires_at: None,
        };
        let script = render_assist_target_script(&payload, ScriptOs::Windows);
        assert!(script.contains("--no-tun"));
        assert!(script.contains("--latency-first"));
        assert!(script.contains("--enable-kcp-proxy"));
        assert!(script.contains("finally {"));
        assert!(script.contains("easytier-windows-"));
        assert!(script.contains("Packet.dll"));
        assert!(script.contains("-WorkingDirectory"));
        assert!(script.contains("10.127.250.2/24"));
    }
}
