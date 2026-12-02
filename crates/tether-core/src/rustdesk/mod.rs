use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use crate::error::{Result, TetherError};
use crate::peers::is_fake_ip;
use crate::platform::current_platform;

pub const RUSTDESK_DIRECT_PORT: u16 = 21118;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustDeskInspection {
    pub installed: bool,
    pub binary_path: Option<PathBuf>,
    pub config_dir: Option<PathBuf>,
    pub config2_path: Option<PathBuf>,
    pub direct_server_enabled: bool,
    pub port_21118_listening: bool,
    pub local_ip_addr_setting: Option<String>,
    pub local_ip_is_fake_ip: bool,
    pub has_permanent_password_configured: bool,
    pub i444_enabled_risk: bool,
    pub hw_codecs_detected: Vec<String>,
    pub gpu_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectServerUpdateResult {
    pub changed: bool,
    pub config_path: PathBuf,
    pub backup_path: Option<PathBuf>,
    pub permanent_password_hint: Option<String>,
}

/// Inspects local RustDesk installation, config, hardware codecs, and port 21118 status (read-only).
/// Strictly never exposes or logs any password value.
pub async fn inspect_local() -> RustDeskInspection {
    let platform = current_platform();
    let binary_path = platform.rustdesk_binary_path();
    let config_dir = platform.rustdesk_config_dir();
    let config2_path = config_dir.as_ref().map(|d| d.join("RustDesk2.toml"));

    let mut direct_server_enabled = false;
    let mut local_ip_addr_setting = None;
    let mut local_ip_is_fake_ip = false;
    let mut has_permanent_password_configured = false;
    let mut i444_enabled_risk = false;

    if let Some(p) = &config2_path {
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(doc) = raw.parse::<toml_edit::DocumentMut>() {
                if let Some(opts) = doc.get("options").and_then(|v| v.as_table()) {
                    if let Some(ds) = opts.get("direct-server").and_then(|v| v.as_str()) {
                        direct_server_enabled = ds.eq_ignore_ascii_case("Y");
                    }
                    if let Some(lip) = opts.get("local-ip-addr").and_then(|v| v.as_str()) {
                        local_ip_addr_setting = Some(lip.to_string());
                        if let Ok(ip) = lip.parse::<Ipv4Addr>() {
                            local_ip_is_fake_ip = is_fake_ip(IpAddr::V4(ip));
                        }
                    }
                    if let Some(vm) = opts.get("verification-method").and_then(|v| v.as_str()) {
                        if vm.contains("permanent") || vm.contains("both") {
                            has_permanent_password_configured = true;
                        }
                    }
                    if let Some(i444) = opts
                        .get("enable-i444")
                        .or_else(|| opts.get("i444"))
                        .and_then(|v| v.as_str())
                    {
                        if i444.eq_ignore_ascii_case("Y") {
                            i444_enabled_risk = true;
                        }
                    }
                }
            }
        }
    }

    // Check RustDesk.toml only for boolean presence of non-empty password (NEVER read/store value!)
    if let Some(dir) = &config_dir {
        let rd1 = dir.join("RustDesk.toml");
        if let Ok(raw) = fs::read_to_string(&rd1) {
            if let Ok(doc) = raw.parse::<toml_edit::DocumentMut>() {
                if let Some(pw) = doc.get("password").and_then(|v| v.as_str()) {
                    if !pw.trim().is_empty() {
                        has_permanent_password_configured = true;
                    }
                }
            }
        }
        // Check peers/*.toml for i444 chroma subsampling risk
        let peers_dir = dir.join("peers");
        if let Ok(entries) = fs::read_dir(&peers_dir) {
            for entry in entries.flatten() {
                if let Ok(txt) = fs::read_to_string(entry.path()) {
                    if txt.contains("i444 = 'Y'") || txt.contains("i444 = \"Y\"") {
                        i444_enabled_risk = true;
                        break;
                    }
                }
            }
        }
    }

    let hw_codecs_detected = detect_hw_codecs(config_dir.as_deref());
    let gpu_summary = detect_gpu_summary();
    let port_21118_listening = probe_tcp_port(
        "127.0.0.1",
        RUSTDESK_DIRECT_PORT,
        Duration::from_millis(600),
    )
    .await;

    RustDeskInspection {
        installed: binary_path.is_some()
            || config_dir.as_ref().map(|d| d.exists()).unwrap_or(false),
        binary_path,
        config_dir,
        config2_path,
        direct_server_enabled,
        port_21118_listening,
        local_ip_addr_setting,
        local_ip_is_fake_ip,
        has_permanent_password_configured,
        i444_enabled_risk,
        hw_codecs_detected,
        gpu_summary,
    }
}

/// Losslessly ensures `direct-server = 'Y'` in `RustDesk2.toml`.
/// Strictly NEVER touches, overwrites, or deletes any password field.
pub fn enable_direct_server(config_dir: &Path) -> Result<DirectServerUpdateResult> {
    fs::create_dir_all(config_dir).map_err(|e| TetherError::file_io(config_dir, e))?;
    let path = config_dir.join("RustDesk2.toml");

    let (raw, backup_path) = if path.exists() {
        let content = fs::read_to_string(&path).map_err(|e| TetherError::file_io(&path, e))?;
        let bak = config_dir.join("RustDesk2.toml.tetherdesk.bak");
        if !bak.exists() {
            let _ = fs::write(&bak, &content);
        }
        (content, Some(bak))
    } else {
        (String::new(), None)
    };

    let (updated, changed) = patch_direct_server_toml(&raw)?;
    if changed {
        crate::config::atomic_write_private(&path, updated.as_bytes())?;
    }

    let has_pw = check_permanent_password_present(config_dir, &updated);
    let hint = if !has_pw {
        Some(
            "Note: No permanent RustDesk password was detected. TetherDesk never modifies your RustDesk password; set one in RustDesk -> Settings -> Security if you want unattended access."
                .to_string(),
        )
    } else {
        None
    };

    Ok(DirectServerUpdateResult {
        changed,
        config_path: path,
        backup_path,
        permanent_password_hint: hint,
    })
}

/// Pure function that updates ONLY `[options].direct-server = 'Y'` using `toml_edit`, preserving
/// all comments, formatting, and existing settings verbatim.
pub fn patch_direct_server_toml(raw: &str) -> Result<(String, bool)> {
    let mut doc = raw
        .parse::<toml_edit::DocumentMut>()
        .map_err(|e| TetherError::RustDesk(format!("failed to parse RustDesk2.toml: {e}")))?;

    if !doc.contains_key("options") {
        doc["options"] = toml_edit::Item::Table(toml_edit::Table::new());
    }

    let opts = doc["options"]
        .as_table_mut()
        .ok_or_else(|| TetherError::RustDesk("RustDesk2.toml `[options]` is not a table".into()))?;

    let already_enabled = opts
        .get("direct-server")
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case("Y"))
        .unwrap_or(false);

    if already_enabled {
        return Ok((raw.to_string(), false));
    }

    opts["direct-server"] = toml_edit::value("Y");
    Ok((doc.to_string(), true))
}

fn check_permanent_password_present(config_dir: &Path, config2_raw: &str) -> bool {
    if config2_raw.contains("use-permanent-password") || config2_raw.contains("use-both-passwords")
    {
        return true;
    }
    let rd1 = config_dir.join("RustDesk.toml");
    if let Ok(raw) = fs::read_to_string(rd1) {
        if let Ok(doc) = raw.parse::<toml_edit::DocumentMut>() {
            if let Some(pw) = doc.get("password").and_then(|v| v.as_str()) {
                return !pw.trim().is_empty();
            }
        }
    }
    false
}

fn detect_hw_codecs(config_dir: Option<&Path>) -> Vec<String> {
    let mut found = Vec::new();
    if let Some(dir) = config_dir {
        let hw_path = dir.join("RustDesk_hwcodec.toml");
        if let Ok(raw) = fs::read_to_string(hw_path) {
            for kw in ["videotoolbox", "nvenc", "vaapi", "qsv", "amf"] {
                if raw.to_ascii_lowercase().contains(kw) {
                    found.push(kw.to_string());
                }
            }
        }
    }
    if cfg!(target_os = "macos") && !found.iter().any(|c| c == "videotoolbox") {
        found.push("videotoolbox (Apple Silicon/macOS native)".to_string());
    }
    if cfg!(target_os = "linux") {
        if let Ok(out) = Command::new("nvidia-smi")
            .args(["--query-gpu=name", "--format=csv,noheader"])
            .output()
        {
            if out.status.success() && !out.stdout.is_empty() && !found.iter().any(|c| c == "nvenc")
            {
                found.push("nvenc (NVIDIA GPU present)".to_string());
            }
        }
    }
    found
}

fn detect_gpu_summary() -> Option<String> {
    if cfg!(target_os = "linux") {
        let out = Command::new("nvidia-smi")
            .args(["--query-gpu=name,driver_version", "--format=csv,noheader"])
            .output()
            .ok()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    } else if cfg!(target_os = "macos") {
        return Some(format!("Apple {} VideoToolbox", std::env::consts::ARCH));
    }
    None
}

/// Checks if a TCP port (`21118` or `22`) accepts connections within `timeout`.
pub async fn probe_tcp_port(host: &str, port: u16, timeout: Duration) -> bool {
    if let Ok(ip) = host.parse::<IpAddr>() {
        let addr = SocketAddr::new(ip, port);
        return tokio::time::timeout(timeout, TcpStream::connect(addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false);
    }
    tokio::time::timeout(timeout, TcpStream::connect((host, port)))
        .await
        .map(|r| r.is_ok())
        .unwrap_or(false)
}

/// Checks end-to-end reachability of a server-speaks-first TCP service (RustDesk `:21118` or
/// OpenSSH `:22`) through a local port-forwarder (e.g. EasyTier `--no-tun`).
///
/// Unlike `probe_tcp_port`, this requires receiving at least 1 greeting byte within `timeout`,
/// avoiding false positives where the local loopback forwarder completes TCP handshake before
/// discovering the remote port is closed, firewalled, or unreachable.
pub async fn probe_tcp_banner(host: &str, port: u16, timeout: Duration) -> bool {
    let fut = async {
        let mut stream = if let Ok(ip) = host.parse::<IpAddr>() {
            TcpStream::connect(SocketAddr::new(ip, port)).await.ok()?
        } else {
            TcpStream::connect((host, port)).await.ok()?
        };
        let mut buf = [0u8; 8];
        match stream.read(&mut buf).await {
            Ok(n) if n > 0 => Some(true),
            _ => Some(false),
        }
    };
    tokio::time::timeout(timeout, fut)
        .await
        .ok()
        .flatten()
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;
    use tokio::net::TcpListener;

    #[test]
    fn patches_direct_server_without_touching_other_fields() {
        let sample = "\
rendezvous_server = 'rs-ny.rustdesk.com:21116'
unlock_pin = ''

[options]
verification-method = 'use-permanent-password'
av1-test = 'Y'
";
        let (patched, changed) = patch_direct_server_toml(sample).unwrap();
        assert!(changed);
        assert!(
            patched.contains("direct-server = \"Y\"") || patched.contains("direct-server = 'Y'")
        );
        assert!(patched.contains("verification-method = 'use-permanent-password'"));
        assert!(patched.contains("av1-test = 'Y'"));

        // Idempotent second call
        let (_, changed2) = patch_direct_server_toml(&patched).unwrap();
        assert!(!changed2);
    }

    #[tokio::test]
    async fn probe_tcp_banner_distinguishes_live_banner_from_silent_forwarder() {
        // 1. Live server-speaks-first listener (simulates RustDesk 21118 / OpenSSH 22)
        let banner_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let banner_port = banner_listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = banner_listener.accept().await {
                let _ = sock.write_all(b"SSH-2.0-test\r\n").await;
            }
        });
        assert!(probe_tcp_banner("127.0.0.1", banner_port, Duration::from_millis(500)).await);

        // 2. Accept-only silent listener (simulates EasyTier local forwarder to dead/firewalled remote)
        let silent_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let silent_port = silent_listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            if let Ok((_sock, _)) = silent_listener.accept().await {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        });
        assert!(!probe_tcp_banner("127.0.0.1", silent_port, Duration::from_millis(180)).await);
    }
}
