use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use ipnet::Ipv4Net;

use crate::error::{Result, TetherError};
use crate::peers::is_fake_ip;
use crate::platform::{
    FirewallStatus, NetworkInterfaceInfo, OsKind, PermissionHint, PlatformAdapter, ProxyPresence,
};

pub struct LinuxPlatform;

impl PlatformAdapter for LinuxPlatform {
    fn os_kind(&self) -> OsKind {
        OsKind::Linux
    }

    fn machine_fingerprint(&self) -> Option<String> {
        for path in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
            if let Ok(raw) = std::fs::read_to_string(path) {
                let id = raw.trim();
                if !id.is_empty() {
                    return Some(id.to_string());
                }
            }
        }
        None
    }

    fn easytier_asset_prefix(&self) -> Result<String> {
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x86_64",
            "aarch64" => "aarch64",
            other => {
                return Err(TetherError::Platform(format!(
                    "unsupported Linux arch: {other}"
                )))
            }
        };
        Ok(format!("easytier-linux-{arch}"))
    }

    fn list_ipv4_interfaces(&self) -> Vec<NetworkInterfaceInfo> {
        let Ok(out) = Command::new("ip")
            .args(["-4", "-o", "addr", "show"])
            .output()
        else {
            return Vec::new();
        };
        parse_linux_ip_addr(&String::from_utf8_lossy(&out.stdout))
    }

    fn route_interface_for(&self, dest: Ipv4Addr) -> Option<String> {
        let out = Command::new("ip")
            .args(["route", "get", &dest.to_string()])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let tokens: Vec<&str> = text.split_whitespace().collect();
        tokens
            .iter()
            .position(|&t| t == "dev")
            .and_then(|i| tokens.get(i + 1))
            .map(|s| (*s).to_string())
    }

    fn detect_proxy(&self) -> ProxyPresence {
        let ifaces = self.list_ipv4_interfaces();
        let fake = ifaces.iter().find(|i| is_fake_ip(IpAddr::V4(i.ipv4)));
        let proc_name = detect_proxy_process_name();
        ProxyPresence {
            detected: fake.is_some() || proc_name.is_some(),
            name: proc_name.or_else(|| fake.map(|i| i.name.clone())),
            fake_ip_interface: fake.map(|i| i.name.clone()),
            fake_ip_addr: fake.map(|i| i.ipv4.to_string()),
        }
    }

    fn rustdesk_config_dir(&self) -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".config/rustdesk"))
    }

    fn rustdesk_binary_path(&self) -> Option<PathBuf> {
        for candidate in [
            "/usr/bin/rustdesk",
            "/usr/local/bin/rustdesk",
            "/usr/share/rustdesk/rustdesk",
        ] {
            let p = PathBuf::from(candidate);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    fn launch_rustdesk_connect(&self, target: &str) -> Result<()> {
        let bin = self
            .rustdesk_binary_path()
            .unwrap_or_else(|| PathBuf::from("rustdesk"));
        let mut cmd = Command::new(&bin);
        cmd.args(["--connect", target])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        cmd.spawn().map_err(|e| {
            TetherError::RustDesk(format!(
                "failed to launch `{}` --connect {target}: {e}",
                bin.display()
            ))
        })?;
        Ok(())
    }

    fn check_firewall_21118(&self) -> FirewallStatus {
        if let Ok(out) = Command::new("ufw").arg("status").output() {
            let txt = String::from_utf8_lossy(&out.stdout).to_string();
            if txt.contains("Status: active") {
                let allowed = txt.contains("21118");
                return FirewallStatus {
                    enabled: Some(true),
                    port_21118_note: if allowed {
                        "UFW is active and port 21118 appears allowed".into()
                    } else {
                        "UFW is active and port 21118 was not found in rules (consider `sudo ufw allow 21118/tcp`)".into()
                    },
                };
            } else if txt.contains("Status: inactive") {
                return FirewallStatus {
                    enabled: Some(false),
                    port_21118_note: "UFW firewall is inactive (port 21118 unrestricted)".into(),
                };
            }
        }
        FirewallStatus {
            enabled: None,
            port_21118_note: "Could not inspect firewall status without root privileges (verify TCP 21118 is allowed)".into(),
        }
    }

    fn check_permissions(&self) -> Vec<PermissionHint> {
        let mut hints = Vec::new();
        let is_wayland = detect_wayland_session();
        if is_wayland {
            hints.push(PermissionHint {
                area: "Linux Wayland Unattended Access".into(),
                status: "warn".into(),
                detail: "Active Wayland graphical session detected. GNOME/KDE portals may require a one-time screen-share confirmation dialog unless unattended portal/X11 session is configured for RustDesk.".into(),
            });
        }
        hints
    }

    fn render_service_manifest(
        &self,
        service_name: &str,
        easytier_bin: &str,
        config_path: &str,
        rpc_portal: &str,
        _log_dir: &str,
    ) -> String {
        format!(
            r#"[Unit]
Description=TetherDesk EasyTier Mesh ({service_name})
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart={easytier_bin} -c {config_path} --rpc-portal {rpc_portal}
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
"#
        )
    }
}

fn detect_proxy_process_name() -> Option<String> {
    let out = Command::new("ps").args(["-eo", "comm"]).output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    for needle in [
        "FlClash",
        "FlClashCore",
        "mihomo",
        "clash-meta",
        "clash",
        "sing-box",
    ] {
        if txt.lines().any(|l| l.contains(needle)) {
            return Some(needle.to_string());
        }
    }
    None
}

fn detect_wayland_session() -> bool {
    if std::env::var("XDG_SESSION_TYPE")
        .map(|v| v.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
    {
        return true;
    }
    if let Ok(out) = Command::new("loginctl")
        .args(["list-sessions", "--no-legend"])
        .output()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        for line in txt.lines() {
            if let Some(sid) = line.split_whitespace().next() {
                if let Ok(info) = Command::new("loginctl")
                    .args(["show-session", sid, "-p", "Type", "-p", "State"])
                    .output()
                {
                    let s = String::from_utf8_lossy(&info.stdout);
                    if s.contains("Type=wayland") && s.contains("State=active") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn parse_linux_ip_addr(output: &str) -> Vec<NetworkInterfaceInfo> {
    let mut res = Vec::new();
    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4 && parts[2] == "inet" {
            let name = parts[1].to_string();
            if let Ok(net) = parts[3].parse::<Ipv4Net>() {
                res.push(NetworkInterfaceInfo {
                    name,
                    ipv4: net.addr(),
                    cidr: Some(net.trunc()),
                });
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_ip_addr_output() {
        let sample = "\
1: lo    inet 127.0.0.1/8 scope host lo
2: enp5s0    inet 10.4.18.11/24 brd 10.4.18.255 scope global enp5s0
4: FlClash    inet 198.18.0.1/30 scope global FlClash
5: tun0    inet 10.126.126.1/24 scope global tun0
";
        let ifaces = parse_linux_ip_addr(sample);
        assert_eq!(ifaces.len(), 4);
        assert_eq!(ifaces[2].name, "FlClash");
        assert_eq!(ifaces[2].ipv4, Ipv4Addr::new(198, 18, 0, 1));
        assert_eq!(ifaces[3].cidr.unwrap().to_string(), "10.126.126.0/24");
    }
}
