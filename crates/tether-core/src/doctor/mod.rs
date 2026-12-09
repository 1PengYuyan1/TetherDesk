use std::net::Ipv4Addr;
use std::time::Duration;

use ipnet::Ipv4Net;
use serde::{Deserialize, Serialize};

use crate::config::TetherConfig;
use crate::easytier;
use crate::peers;
use crate::platform::current_platform;
use crate::rustdesk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckSeverity {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckItem {
    pub category: String,
    pub title: String,
    pub severity: CheckSeverity,
    pub summary: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FixAction {
    EnableRustDeskDirectServer { description: String },
    RefreshBootstrapPeers { description: String },
    SyncSshConfig { description: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub checks: Vec<CheckItem>,
    pub fix_actions: Vec<FixAction>,
    /// Copy-pasteable FlClash / Clash / Mihomo YAML override snippet (NEVER written automatically).
    pub proxy_yaml_snippet: Option<String>,
}

/// Runs the full 6-pillar read-only diagnostic check with ZERO side effects.
pub async fn run_doctor(cfg: &TetherConfig) -> DiagnosticReport {
    let mut checks = Vec::new();
    let mut fix_actions = Vec::new();
    let platform = current_platform();

    // 1. EasyTier runtime integrity (Windows sidecar DLLs) + instance, P2P vs Relay, RTT & loss
    let missing_dlls = easytier::missing_windows_runtime_files(cfg);
    if !missing_dlls.is_empty() {
        let missing_packet = missing_dlls
            .iter()
            .any(|name| name.eq_ignore_ascii_case("Packet.dll"));
        checks.push(CheckItem {
            category: "EasyTier".into(),
            title: "Windows Runtime Libraries".into(),
            severity: if missing_packet {
                CheckSeverity::Fail
            } else {
                CheckSeverity::Warn
            },
            summary: format!(
                "Missing {} in {}",
                missing_dlls.join(", "),
                cfg.bin_dir().display()
            ),
            detail: Some(
                "easytier-core.exe requires Packet.dll (and wintun.dll for TUN mode) in the same directory. Click 'Upgrade EasyTier Core' in Settings, run `tether init`, or re-run install.ps1 to automatically download the complete official EasyTier package.".into(),
            ),
        });
    }

    let node_status = easytier::query_node_status_async(cfg).await;
    if !node_status.running {
        checks.push(CheckItem {
            category: "EasyTier".into(),
            title: "TetherDesk Mesh Instance".into(),
            severity: if cfg.network.is_some() {
                CheckSeverity::Fail
            } else {
                CheckSeverity::Warn
            },
            summary: format!("Not running on RPC {}", cfg.rpc_portal()),
            detail: Some(
                "Run `tether init` or `tether join <token>` to start the isolated TetherDesk mesh."
                    .into(),
            ),
        });
    } else {
        let peers_list = easytier::query_peers_async(cfg).await.unwrap_or_default();
        let remote_mesh: Vec<_> = peers_list
            .iter()
            .filter(|p| !p.is_local && !p.is_public_server)
            .collect();
        let p2p_count = remote_mesh
            .iter()
            .filter(|p| p.cost.eq_ignore_ascii_case("p2p"))
            .count();
        let relay_count = remote_mesh.len().saturating_sub(p2p_count);

        let sev = if remote_mesh.is_empty() || relay_count > 0 {
            CheckSeverity::Warn
        } else {
            CheckSeverity::Pass
        };

        let detail = if remote_mesh.is_empty() {
            Some("Mesh is online locally, waiting for other devices to join.".into())
        } else {
            let lines: Vec<String> = remote_mesh
                .iter()
                .map(|p| {
                    format!(
                        "{} ({}) -> {} | RTT {}ms | loss {}",
                        p.hostname, p.ipv4, p.cost, p.lat_ms, p.loss_rate
                    )
                })
                .collect();
            Some(lines.join("; "))
        };

        checks.push(CheckItem {
            category: "EasyTier".into(),
            title: "Mesh Connectivity & P2P Path".into(),
            severity: sev,
            summary: format!(
                "Online ({}) — {} P2P, {} Relay (mode={:?}, rpc={})",
                node_status.ipv4_addr.as_deref().unwrap_or("no-ip"),
                p2p_count,
                relay_count,
                cfg.runtime_mode,
                cfg.rpc_portal()
            ),
            detail,
        });

        if !remote_mesh.is_empty() {
            fix_actions.push(FixAction::SyncSshConfig {
                description: format!(
                    "Sync {} online mesh host(s) into `~/.ssh/config` TetherDesk managed block",
                    remote_mesh.len()
                ),
            });
        }
    }

    // 2. Public bootstrap peers health (Fake-IP-bypass probe)
    let configured_peers: Vec<String> = cfg
        .network
        .as_ref()
        .map(|n| n.peers.clone())
        .unwrap_or_default();
    if configured_peers.is_empty() {
        checks.push(CheckItem {
            category: "Bootstrap Peers".into(),
            title: "Public Rendezvous Nodes".into(),
            severity: CheckSeverity::Warn,
            summary: "No bootstrap peers configured yet".into(),
            detail: Some(
                "Run `tether peers refresh` or `tether init` to probe live public nodes.".into(),
            ),
        });
    } else {
        let probed = peers::probe_peers(&configured_peers, Duration::from_secs(3)).await;
        let alive = probed.iter().filter(|p| p.reachable).count();
        let fake_bypassed = probed.iter().filter(|p| p.fake_ip_bypassed).count();
        let sev = if alive == 0 {
            CheckSeverity::Fail
        } else if alive < configured_peers.len() {
            CheckSeverity::Warn
        } else {
            CheckSeverity::Pass
        };
        let detail = probed
            .iter()
            .map(|p| {
                if p.reachable {
                    format!(
                        "OK {} ({:.1}ms, {})",
                        p.uri,
                        p.rtt_ms.unwrap_or(0.0),
                        p.reason
                    )
                } else {
                    format!("FAIL {} ({})", p.uri, p.reason)
                }
            })
            .collect::<Vec<_>>()
            .join("; ");

        checks.push(CheckItem {
            category: "Bootstrap Peers".into(),
            title: "Public Rendezvous Nodes".into(),
            severity: sev,
            summary: format!(
                "{alive}/{} configured peer(s) reachable (Fake-IP bypassed on {fake_bypassed})",
                configured_peers.len()
            ),
            detail: Some(detail),
        });

        if alive < configured_peers.len() {
            fix_actions.push(FixAction::RefreshBootstrapPeers {
                description: "Refresh bootstrap peers with live deterministic rendezvous selection"
                    .into(),
            });
        }
    }

    // 3. Proxy coexistence (FlClash / Clash / Mihomo TUN & Fake-IP route hijacking check)
    let proxy = platform.detect_proxy();
    let subnet_str = cfg
        .network
        .as_ref()
        .map(|n| n.subnet.as_str())
        .unwrap_or("10.127.0.0/16");

    let mut proxy_yaml_snippet = None;
    if proxy.detected {
        let mut route_hijacked = false;
        let mut route_note = String::new();
        if let Ok(net) = subnet_str.parse::<Ipv4Net>() {
            let oct = net.network().octets();
            let probe_dest = Ipv4Addr::new(oct[0], oct[1], oct[2], oct[3].saturating_add(2));
            if let Some(out_iface) = platform.route_interface_for(probe_dest) {
                if proxy
                    .fake_ip_interface
                    .as_deref()
                    .map(|f| f == out_iface)
                    .unwrap_or(false)
                {
                    route_hijacked = true;
                    route_note = format!(
                        "Route to {probe_dest} currently exits via proxy TUN `{out_iface}`!"
                    );
                } else {
                    route_note =
                        format!("Route to {probe_dest} exits via `{out_iface}` (not hijacked).");
                }
            }
        }

        proxy_yaml_snippet = Some(render_clash_override_yaml(subnet_str));

        checks.push(CheckItem {
            category: "Proxy Coexistence".into(),
            title: "FlClash / Clash / Mihomo TUN".into(),
            severity: if route_hijacked {
                CheckSeverity::Fail
            } else {
                CheckSeverity::Warn
            },
            summary: format!(
                "Detected {} (Fake-IP iface: {}, addr: {})",
                proxy.name.as_deref().unwrap_or("TUN proxy"),
                proxy.fake_ip_interface.as_deref().unwrap_or("n/a"),
                proxy.fake_ip_addr.as_deref().unwrap_or("n/a"),
            ),
            detail: Some(format!(
                "{route_note} TetherDesk never auto-edits your proxy config; copy the YAML override snippet below into FlClash/Mihomo if needed."
            )),
        });
    } else {
        checks.push(CheckItem {
            category: "Proxy Coexistence".into(),
            title: "TUN / Fake-IP Proxy".into(),
            severity: CheckSeverity::Pass,
            summary: "No conflicting TUN Fake-IP proxy detected".into(),
            detail: None,
        });
    }

    // 4. RustDesk direct-server, port 21118, firewall
    let rd = rustdesk::inspect_local().await;
    let fw = platform.check_firewall_21118();
    let rd_sev = if !rd.installed || !rd.direct_server_enabled || !rd.port_21118_listening {
        CheckSeverity::Fail
    } else if rd.local_ip_is_fake_ip || !rd.has_permanent_password_configured {
        CheckSeverity::Warn
    } else {
        CheckSeverity::Pass
    };

    let mut rd_notes = vec![fw.port_21118_note];
    if rd.local_ip_is_fake_ip {
        rd_notes.push(format!(
            "RustDesk2.toml `local-ip-addr` is `{}` (Fake-IP from proxy TUN); inbound direct connections on `*:21118` still work via virtual IP.",
            rd.local_ip_addr_setting.as_deref().unwrap_or("198.18.0.1")
        ));
    }
    if !rd.has_permanent_password_configured {
        rd_notes.push(
            "No permanent password detected (set one inside RustDesk UI for unattended login)."
                .into(),
        );
    }

    checks.push(CheckItem {
        category: "RustDesk".into(),
        title: "Direct IP Server & Port 21118".into(),
        severity: rd_sev,
        summary: format!(
            "installed={} | direct-server={} | 21118 listening={}",
            rd.installed,
            if rd.direct_server_enabled { "Y" } else { "N" },
            rd.port_21118_listening
        ),
        detail: Some(rd_notes.join(" ")),
    });

    if rd.installed && !rd.direct_server_enabled {
        fix_actions.push(FixAction::EnableRustDeskDirectServer {
            description:
                "Set `direct-server = 'Y'` in RustDesk2.toml (preserves existing password)".into(),
        });
    }

    // 5. Hardware codec & quality (NVENC / VideoToolbox + i444 risk)
    let codec_sev = if rd.i444_enabled_risk || rd.hw_codecs_detected.is_empty() {
        CheckSeverity::Warn
    } else {
        CheckSeverity::Pass
    };
    let codec_summary = if rd.hw_codecs_detected.is_empty() {
        "No hardware encoder detected (may use CPU software encoding)".into()
    } else {
        format!(
            "HW codecs: {} ({})",
            rd.hw_codecs_detected.join(", "),
            rd.gpu_summary.as_deref().unwrap_or("GPU")
        )
    };
    let codec_detail = if rd.i444_enabled_risk {
        Some("Detected `i444` (4:4:4 chroma) in RustDesk config — 4:4:4 frequently forces fallback from NVENC/VideoToolbox hardware encoding to high-CPU software encoding. Disable 4:4:4 for silky-smooth low-latency streaming.".into())
    } else {
        Some("4:4:4 software-fallback risk not detected.".into())
    };

    checks.push(CheckItem {
        category: "Video & Codec".into(),
        title: "Hardware Encoding & Quality".into(),
        severity: codec_sev,
        summary: codec_summary,
        detail: codec_detail,
    });

    // 6. OS Permissions / Wayland / macOS Screen Recording
    let perm_hints = platform.check_permissions();
    for hint in perm_hints {
        checks.push(CheckItem {
            category: "OS Permissions".into(),
            title: hint.area,
            severity: if hint.status == "warn" {
                CheckSeverity::Warn
            } else {
                CheckSeverity::Pass
            },
            summary: hint.detail,
            detail: None,
        });
    }

    DiagnosticReport {
        checks,
        fix_actions,
        proxy_yaml_snippet,
    }
}

/// Generates a clean, copy-pasteable FlClash / Mihomo / Clash Meta override YAML snippet
/// that excludes the TetherDesk mesh CIDR from TUN hijacking and routes it `DIRECT`.
pub fn render_clash_override_yaml(subnet: &str) -> String {
    format!(
        r#"# FlClash / Mihomo Override Snippet (copy into Profile Override; NOT auto-applied)
tun:
  route-exclude-address:
    - {subnet}
    - 10.127.250.0/24

rules:
  - IP-CIDR,{subnet},DIRECT,no-resolve
  - IP-CIDR,10.127.250.0/24,DIRECT,no-resolve
  - PROCESS-NAME,easytier-core,DIRECT
  - PROCESS-NAME,RustDesk,DIRECT
  - PROCESS-NAME,rustdesk,DIRECT
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clash_override_yaml_excludes_mesh_and_assist_subnets() {
        let yaml = render_clash_override_yaml("10.127.42.0/24");
        assert!(yaml.contains("10.127.42.0/24"));
        assert!(yaml.contains("10.127.250.0/24"));
        assert!(yaml.contains("PROCESS-NAME,easytier-core,DIRECT"));
        assert!(yaml.contains("IP-CIDR,10.127.42.0/24,DIRECT,no-resolve"));
    }
}
