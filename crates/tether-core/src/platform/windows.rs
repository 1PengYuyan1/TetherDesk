use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use ipnet::Ipv4Net;

use crate::error::{Result, TetherError};
use crate::peers::is_fake_ip;
use crate::platform::{
    FirewallStatus, NetworkInterfaceInfo, OsKind, PermissionHint, PlatformAdapter, ProxyPresence,
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[allow(unused_mut)]
fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Full Windows platform adapter (locale-independent PowerShell + native CLI fallbacks).
pub struct WindowsPlatform;

impl PlatformAdapter for WindowsPlatform {
    fn os_kind(&self) -> OsKind {
        OsKind::Windows
    }

    fn machine_fingerprint(&self) -> Option<String> {
        let out = hidden_command("reg")
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Cryptography",
                "/v",
                "MachineGuid",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        parse_windows_machine_guid(&String::from_utf8_lossy(&out.stdout))
    }

    fn easytier_asset_prefix(&self) -> Result<String> {
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x86_64",
            "aarch64" => "arm64",
            other => {
                return Err(TetherError::Platform(format!(
                    "unsupported Windows arch: {other}"
                )))
            }
        };
        Ok(format!("easytier-windows-{arch}"))
    }

    fn list_ipv4_interfaces(&self) -> Vec<NetworkInterfaceInfo> {
        // PowerShell JSON is locale-independent (unlike `ipconfig` / `netsh` on Chinese Windows).
        if let Ok(out) = hidden_command("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-NetIPAddress -AddressFamily IPv4 | Select-Object InterfaceAlias,IPAddress,PrefixLength | ConvertTo-Json -Compress",
            ])
            .output()
        {
            if out.status.success() {
                let parsed =
                    parse_windows_net_ip_json(&String::from_utf8_lossy(&out.stdout));
                if !parsed.is_empty() {
                    return parsed;
                }
            }
        }

        // Fallback: parse `ipconfig` output if PowerShell cmdlet is unavailable.
        if let Ok(out) = hidden_command("ipconfig").output() {
            return parse_windows_ipconfig(&String::from_utf8_lossy(&out.stdout));
        }

        Vec::new()
    }

    fn route_interface_for(&self, dest: Ipv4Addr) -> Option<String> {
        let script = format!(
            "$r = Find-NetRoute -RemoteIPAddress '{}' -ErrorAction SilentlyContinue | Select-Object -First 1; if ($r) {{ (Get-NetIPInterface -InterfaceIndex $r.InterfaceIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Select-Object -First 1).InterfaceAlias }}",
            dest
        );
        let out = hidden_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let alias = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if alias.is_empty() {
            None
        } else {
            Some(alias)
        }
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
        if let Some(cfg) = dirs::config_dir() {
            let user_dir = cfg.join("RustDesk").join("config");
            if user_dir.exists() {
                return Some(user_dir);
            }
            // Prefer the standard user config path even before RustDesk creates it, unless
            // the Windows Service profile config already exists.
            let service_dir = PathBuf::from(
                r"C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\config",
            );
            if service_dir.exists() {
                return Some(service_dir);
            }
            return Some(user_dir);
        }
        None
    }

    fn rustdesk_binary_path(&self) -> Option<PathBuf> {
        let mut candidates = vec![
            PathBuf::from(r"C:\Program Files\RustDesk\rustdesk.exe"),
            PathBuf::from(r"C:\Program Files (x86)\RustDesk\rustdesk.exe"),
        ];
        if let Some(local_app) = dirs::data_local_dir() {
            candidates.push(
                local_app
                    .join("Programs")
                    .join("RustDesk")
                    .join("rustdesk.exe"),
            );
        }
        for p in candidates {
            if p.is_file() {
                return Some(p);
            }
        }
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                let p = dir.join("rustdesk.exe");
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }

    fn launch_rustdesk_connect(&self, target: &str) -> Result<()> {
        if let Some(bin) = self.rustdesk_binary_path() {
            Command::new(&bin)
                .args(["--connect", target])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| {
                    TetherError::RustDesk(format!(
                        "failed to launch `{}` --connect {target}: {e}",
                        bin.display()
                    ))
                })?;
            return Ok(());
        }

        let uri = format!("rustdesk://{target}");
        let status = hidden_command("cmd")
            .args(["/C", "start", "", &uri])
            .status()
            .map_err(|e| TetherError::RustDesk(format!("failed to invoke `start {uri}`: {e}")))?;
        if !status.success() {
            return Err(TetherError::RustDesk(format!(
                "RustDesk was not found in Program Files and `start {uri}` exited with {status}"
            )));
        }
        Ok(())
    }

    fn check_firewall_21118(&self) -> FirewallStatus {
        let script = r#"$profiles = @(Get-NetFirewallProfile -ErrorAction SilentlyContinue | Where-Object { $_.Enabled }); $has21118 = @(Get-NetFirewallRule -Direction Inbound -Enabled True -Action Allow -ErrorAction SilentlyContinue | Get-NetFirewallPortFilter -ErrorAction SilentlyContinue | Where-Object { $_.LocalPort -eq '21118' -or $_.LocalPort -contains '21118' }).Count -gt 0; $hasRd = @(Get-NetFirewallRule -Direction Inbound -Enabled True -Action Allow -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*RustDesk*' }).Count -gt 0; @{ enabled = ($profiles.Count -gt 0); allowed = ($has21118 -or $hasRd); activeProfiles = ($profiles.Name -join ',') } | ConvertTo-Json -Compress"#;
        match hidden_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
        {
            Ok(out) if out.status.success() => {
                parse_windows_firewall_json(&String::from_utf8_lossy(&out.stdout))
            }
            _ => FirewallStatus {
                enabled: None,
                port_21118_note: "Could not query Windows Defender Firewall (verify inbound TCP 21118 or RustDesk is allowed)".into(),
            },
        }
    }

    fn check_permissions(&self) -> Vec<PermissionHint> {
        vec![PermissionHint {
            area: "Windows UAC & Defender Firewall".into(),
            status: "remind".into(),
            detail: "For unattended RustDesk control over UAC prompts, install RustDesk as a Windows Service; allow RustDesk through Windows Defender Firewall on Private/Public networks for port 21118.".into(),
        }]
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
            "sc.exe create {service_name} binPath= \"\\\"{easytier_bin}\\\" -c \\\"{config_path}\\\" --rpc-portal {rpc_portal}\" start= auto"
        )
    }
}

fn detect_proxy_process_name() -> Option<String> {
    let out = hidden_command("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_windows_tasklist_proxy(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_windows_machine_guid(output: &str) -> Option<String> {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.to_ascii_lowercase().starts_with("machineguid") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if let Some(val) = parts.last() {
                let clean = val.trim();
                if !clean.is_empty() && !clean.eq_ignore_ascii_case("REG_SZ") {
                    return Some(clean.to_string());
                }
            }
        }
    }
    None
}

pub fn parse_windows_net_ip_json(raw: &str) -> Vec<NetworkInterfaceInfo> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Vec::new();
    };
    let items: Vec<&serde_json::Value> = match &val {
        serde_json::Value::Array(arr) => arr.iter().collect(),
        serde_json::Value::Object(_) => vec![&val],
        _ => return Vec::new(),
    };

    let mut out = Vec::new();
    for item in items {
        let Some(name) = item.get("InterfaceAlias").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(ip_str) = item.get("IPAddress").and_then(|v| v.as_str()) else {
            continue;
        };
        let Ok(ipv4) = ip_str.parse::<Ipv4Addr>() else {
            continue;
        };
        let prefix = item
            .get("PrefixLength")
            .and_then(|v| v.as_u64())
            .and_then(|p| u8::try_from(p).ok())
            .filter(|&p| p <= 32)
            .unwrap_or(32);
        let cidr = Ipv4Net::new(ipv4, prefix).ok().map(|n| n.trunc());
        out.push(NetworkInterfaceInfo {
            name: name.to_string(),
            ipv4,
            cidr,
        });
    }
    out
}

pub fn parse_windows_ipconfig(output: &str) -> Vec<NetworkInterfaceInfo> {
    let mut res = Vec::new();
    let mut current_iface = "Windows Adapter".to_string();
    let mut pending_ip: Option<Ipv4Addr> = None;

    for line in output.lines() {
        if !line.starts_with(' ') && !line.starts_with('\t') && line.trim_end().ends_with(':') {
            if let Some(ip) = pending_ip.take() {
                res.push(NetworkInterfaceInfo {
                    name: current_iface.clone(),
                    ipv4: ip,
                    cidr: Ipv4Net::new(ip, 24).ok().map(|n| n.trunc()),
                });
            }
            current_iface = line.trim().trim_end_matches(':').to_string();
            continue;
        }
        let trimmed = line.trim();
        if let Some((_, rhs)) = trimmed.split_once(':') {
            let candidate = rhs.trim().split('(').next().unwrap_or("").trim();
            if let Ok(ip) = candidate.parse::<Ipv4Addr>() {
                if let Some(prev_ip) = pending_ip.take() {
                    // Treat this second IPv4 line as subnet mask if valid mask octets (starts with 255/254/252/248/240/224/192/128)
                    let mask_u32 = u32::from(ip);
                    let is_netmask = mask_u32 != 0 && (!mask_u32).wrapping_add(1).is_power_of_two();
                    if is_netmask {
                        let prefix = mask_u32.count_ones() as u8;
                        let cidr = Ipv4Net::new(prev_ip, prefix).ok().map(|n| n.trunc());
                        res.push(NetworkInterfaceInfo {
                            name: current_iface.clone(),
                            ipv4: prev_ip,
                            cidr,
                        });
                    } else {
                        res.push(NetworkInterfaceInfo {
                            name: current_iface.clone(),
                            ipv4: prev_ip,
                            cidr: Ipv4Net::new(prev_ip, 24).ok().map(|n| n.trunc()),
                        });
                        pending_ip = Some(ip);
                    }
                } else {
                    pending_ip = Some(ip);
                }
            }
        }
    }
    if let Some(ip) = pending_ip {
        res.push(NetworkInterfaceInfo {
            name: current_iface,
            ipv4: ip,
            cidr: Ipv4Net::new(ip, 24).ok().map(|n| n.trunc()),
        });
    }
    res
}

pub fn parse_windows_tasklist_proxy(csv_output: &str) -> Option<String> {
    const PROXY_EXES: &[(&str, &str)] = &[
        ("flclashcore.exe", "FlClashCore"),
        ("flclash.exe", "FlClash"),
        ("mihomo.exe", "mihomo"),
        ("clash-meta.exe", "clash-meta"),
        ("clash verge.exe", "Clash Verge"),
        ("clash.exe", "clash"),
        ("sing-box.exe", "sing-box"),
        ("v2rayn.exe", "v2rayN"),
    ];
    for line in csv_output.lines() {
        let first_col = line
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .to_ascii_lowercase();
        for (exe, label) in PROXY_EXES {
            if first_col == *exe {
                return Some((*label).to_string());
            }
        }
    }
    None
}

pub fn parse_windows_firewall_json(raw: &str) -> FirewallStatus {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw.trim()) else {
        return FirewallStatus {
            enabled: None,
            port_21118_note: "Could not parse Windows Defender Firewall status".into(),
        };
    };
    let enabled = val.get("enabled").and_then(|v| v.as_bool());
    let allowed = val
        .get("allowed")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let profiles = val
        .get("activeProfiles")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    match enabled {
        Some(true) if allowed => FirewallStatus {
            enabled: Some(true),
            port_21118_note: format!(
                "Windows Defender Firewall is active ({profiles}) and RustDesk/port 21118 appears allowed"
            ),
        },
        Some(true) => FirewallStatus {
            enabled: Some(true),
            port_21118_note: format!(
                "Windows Defender Firewall is active ({profiles}) and no inbound rule for RustDesk/TCP 21118 was found (run `New-NetFirewallRule -DisplayName 'RustDesk Direct' -Direction Inbound -Protocol TCP -LocalPort 21118 -Action Allow`)"
            ),
        },
        Some(false) => FirewallStatus {
            enabled: Some(false),
            port_21118_note: "Windows Defender Firewall is disabled (port 21118 unrestricted)"
                .into(),
        },
        None => FirewallStatus {
            enabled: None,
            port_21118_note: "Could not determine Windows Defender Firewall status".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_windows_net_ip_json_array_and_single() {
        let sample = r#"[
            {"InterfaceAlias":"Ethernet","IPAddress":"192.168.1.25","PrefixLength":24},
            {"InterfaceAlias":"FlClash","IPAddress":"198.18.0.1","PrefixLength":30}
        ]"#;
        let ifaces = parse_windows_net_ip_json(sample);
        assert_eq!(ifaces.len(), 2);
        assert_eq!(ifaces[0].name, "Ethernet");
        assert_eq!(ifaces[0].cidr.unwrap().to_string(), "192.168.1.0/24");
        assert_eq!(ifaces[1].name, "FlClash");
        assert!(is_fake_ip(IpAddr::V4(ifaces[1].ipv4)));

        let single = r#"{"InterfaceAlias":"Wi-Fi","IPAddress":"10.0.0.5","PrefixLength":16}"#;
        let one = parse_windows_net_ip_json(single);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].cidr.unwrap().to_string(), "10.0.0.0/16");
    }

    #[test]
    fn parses_windows_tasklist_proxy_and_machine_guid() {
        let csv = "\"System Idle Process\",\"0\",\"Services\",\"0\",\"8 K\"\r\n\"FlClash.exe\",\"8412\",\"Console\",\"1\",\"64,120 K\"\r\n";
        assert_eq!(
            parse_windows_tasklist_proxy(csv).as_deref(),
            Some("FlClash")
        );

        let reg = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Cryptography\r\n    MachineGuid    REG_SZ    a1b2c3d4-e5f6-7890-abcd-ef1234567890\r\n";
        assert_eq!(
            parse_windows_machine_guid(reg).as_deref(),
            Some("a1b2c3d4-e5f6-7890-abcd-ef1234567890")
        );
    }

    #[test]
    fn parses_windows_firewall_json_variants() {
        let ok = parse_windows_firewall_json(
            r#"{"enabled":true,"allowed":true,"activeProfiles":"Domain,Private"}"#,
        );
        assert_eq!(ok.enabled, Some(true));
        assert!(ok.port_21118_note.contains("allowed"));

        let blocked = parse_windows_firewall_json(
            r#"{"enabled":true,"allowed":false,"activeProfiles":"Public"}"#,
        );
        assert_eq!(blocked.enabled, Some(true));
        assert!(blocked.port_21118_note.contains("New-NetFirewallRule"));
    }
}
