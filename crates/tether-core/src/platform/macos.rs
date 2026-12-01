use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::process::Command;

use ipnet::Ipv4Net;

use crate::error::{Result, TetherError};
use crate::peers::is_fake_ip;
use crate::platform::{
    FirewallStatus, NetworkInterfaceInfo, OsKind, PermissionHint, PlatformAdapter, ProxyPresence,
};

pub struct MacOsPlatform;

impl PlatformAdapter for MacOsPlatform {
    fn os_kind(&self) -> OsKind {
        OsKind::MacOs
    }

    fn machine_fingerprint(&self) -> Option<String> {
        let out = Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .ok()?;
        parse_macos_platform_uuid(&String::from_utf8_lossy(&out.stdout))
    }

    fn easytier_asset_prefix(&self) -> Result<String> {
        let arch = match std::env::consts::ARCH {
            "aarch64" => "aarch64",
            "x86_64" => "x86_64",
            other => {
                return Err(TetherError::Platform(format!(
                    "unsupported macOS arch: {other}"
                )))
            }
        };
        Ok(format!("easytier-macos-{arch}"))
    }

    fn list_ipv4_interfaces(&self) -> Vec<NetworkInterfaceInfo> {
        let Ok(out) = Command::new("ifconfig").output() else {
            return Vec::new();
        };
        parse_macos_ifconfig(&String::from_utf8_lossy(&out.stdout))
    }

    fn route_interface_for(&self, dest: Ipv4Addr) -> Option<String> {
        let out = Command::new("route")
            .args(["-n", "get", &dest.to_string()])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(iface) = trimmed.strip_prefix("interface:") {
                return Some(iface.trim().to_string());
            }
        }
        None
    }

    fn detect_proxy(&self) -> ProxyPresence {
        let ifaces = self.list_ipv4_interfaces();
        let fake = ifaces.iter().find(|i| is_fake_ip(IpAddr::V4(i.ipv4)));

        let proc_name = detect_proxy_process_name();
        ProxyPresence {
            detected: fake.is_some() || proc_name.is_some(),
            name: proc_name.or_else(|| fake.map(|_| "Clash/Mihomo TUN".to_string())),
            fake_ip_interface: fake.map(|i| i.name.clone()),
            fake_ip_addr: fake.map(|i| i.ipv4.to_string()),
        }
    }

    fn rustdesk_config_dir(&self) -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join("Library/Preferences/com.carriez.RustDesk"))
    }

    fn rustdesk_binary_path(&self) -> Option<PathBuf> {
        let p = PathBuf::from("/Applications/RustDesk.app");
        if p.exists() {
            Some(p)
        } else {
            dirs::home_dir()
                .map(|h| h.join("Applications/RustDesk.app"))
                .filter(|p| p.exists())
        }
    }

    fn launch_rustdesk_connect(&self, target: &str) -> Result<()> {
        // On macOS, `open -a RustDesk --args --connect` silently ignores `--args` when RustDesk
        // is already running. Calling the bundle executable directly with `--connect <target>`
        // reliably opens a new remote connection window whether RustDesk is running or not.
        if let Some(app_bundle) = self.rustdesk_binary_path() {
            let inner_bin = app_bundle.join("Contents/MacOS/RustDesk");
            if inner_bin.exists() {
                let mut cmd = Command::new(&inner_bin);
                cmd.args(["--connect", target])
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null());
                #[cfg(unix)]
                {
                    use std::os::unix::process::CommandExt;
                    cmd.process_group(0);
                }
                cmd.spawn().map_err(|e| {
                    TetherError::RustDesk(format!(
                        "failed to launch `{}` --connect {target}: {e}",
                        inner_bin.display()
                    ))
                })?;
                // Explicitly bring the existing RustDesk window to the foreground on macOS
                // (spawning the inner binary opens the session tab but may stay behind TetherDesk).
                let _ = Command::new("open").args(["-a", "RustDesk"]).status();
                return Ok(());
            }
        }

        let uri = format!("rustdesk://{target}");
        let status = Command::new("open")
            .arg(&uri)
            .status()
            .map_err(|e| TetherError::RustDesk(format!("failed to invoke `open {uri}`: {e}")))?;
        if !status.success() {
            return Err(TetherError::RustDesk(format!(
                "`open {uri}` exited with {status}"
            )));
        }
        Ok(())
    }

    fn check_firewall_21118(&self) -> FirewallStatus {
        let out = Command::new("/usr/libexec/ApplicationFirewall/socketfilterfw")
            .arg("--getglobalstate")
            .output();
        match out {
            Ok(o) => {
                let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
                let enabled = txt.to_ascii_lowercase().contains("enabled");
                FirewallStatus {
                    enabled: Some(enabled),
                    port_21118_note: if enabled {
                        "macOS Application Firewall is enabled — ensure RustDesk is allowed to accept incoming connections".into()
                    } else {
                        "macOS Application Firewall is disabled (port 21118 unrestricted)".into()
                    },
                }
            }
            Err(_) => FirewallStatus {
                enabled: None,
                port_21118_note: "Could not query macOS socketfilterfw status".into(),
            },
        }
    }

    fn check_permissions(&self) -> Vec<PermissionHint> {
        vec![
            PermissionHint {
                area: "macOS Screen Recording & Accessibility".into(),
                status: "remind".into(),
                detail: "If controlling this Mac remotely via RustDesk, grant Screen Recording and Accessibility permissions to RustDesk in System Settings -> Privacy & Security.".into(),
            },
        ]
    }

    fn render_service_manifest(
        &self,
        service_name: &str,
        easytier_bin: &str,
        config_path: &str,
        rpc_portal: &str,
        log_dir: &str,
    ) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{service_name}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{easytier_bin}</string>
        <string>-c</string>
        <string>{config_path}</string>
        <string>--rpc-portal</string>
        <string>{rpc_portal}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{log_dir}/easytier.out.log</string>
    <key>StandardErrorPath</key>
    <string>{log_dir}/easytier.err.log</string>
</dict>
</plist>
"#
        )
    }
}

fn detect_proxy_process_name() -> Option<String> {
    let out = Command::new("ps").args(["-axo", "comm"]).output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "FlClash",
        "mihomo",
        "clash-meta",
        "clash",
        "Surge",
        "sing-box",
    ] {
        if txt.lines().any(|l| l.contains(needle)) {
            return Some(needle.to_string());
        }
    }
    None
}

pub fn parse_macos_platform_uuid(output: &str) -> Option<String> {
    for line in output.lines() {
        if line.contains("IOPlatformUUID") {
            if let Some((_, rhs)) = line.split_once('=') {
                let cleaned = rhs.trim().trim_matches('"').trim();
                if !cleaned.is_empty() {
                    return Some(cleaned.to_string());
                }
            }
        }
    }
    None
}

pub fn parse_macos_ifconfig(output: &str) -> Vec<NetworkInterfaceInfo> {
    let mut res = Vec::new();
    let mut current_iface = String::new();
    for line in output.lines() {
        if !line.starts_with('\t') && !line.starts_with(' ') {
            if let Some((name, _)) = line.split_once(':') {
                current_iface = name.trim().to_string();
            }
            continue;
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("inet ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if let Some(ip_str) = parts.first() {
                if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
                    let mut prefix = 32u8;
                    if let Some(idx) = parts.iter().position(|&p| p == "netmask") {
                        if let Some(mask_hex) = parts.get(idx + 1) {
                            if let Ok(mask) =
                                u32::from_str_radix(mask_hex.trim_start_matches("0x"), 16)
                            {
                                prefix = mask.count_ones() as u8;
                            }
                        }
                    }
                    let cidr = Ipv4Net::new(ip, prefix).ok().map(|n| n.trunc());
                    res.push(NetworkInterfaceInfo {
                        name: current_iface.clone(),
                        ipv4: ip,
                        cidr,
                    });
                }
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_macos_ifconfig_utun_and_fake_ip() {
        let sample = "\
utun4: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 9000
\tinet 198.18.0.1 --> 198.18.0.1 netmask 0xfffffffc
utun9: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1360
\tinet 10.126.126.2 --> 10.126.126.2 netmask 0xffffff00
";
        let ifaces = parse_macos_ifconfig(sample);
        assert_eq!(ifaces.len(), 2);
        assert_eq!(ifaces[0].name, "utun4");
        assert_eq!(ifaces[0].ipv4, Ipv4Addr::new(198, 18, 0, 1));
        assert_eq!(ifaces[1].name, "utun9");
        assert_eq!(ifaces[1].cidr.unwrap().to_string(), "10.126.126.0/24");
    }

    #[test]
    fn parses_macos_platform_uuid() {
        let sample = r#"
      "IOPlatformSerialNumber" = "C02XYZ123456"
      "IOPlatformUUID" = "12345678-ABCD-EF01-2345-6789ABCDEF01"
"#;
        assert_eq!(
            parse_macos_platform_uuid(sample).as_deref(),
            Some("12345678-ABCD-EF01-2345-6789ABCDEF01")
        );
    }
}
