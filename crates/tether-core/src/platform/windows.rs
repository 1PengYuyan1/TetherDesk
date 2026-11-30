use std::net::Ipv4Addr;
use std::path::PathBuf;

use crate::error::{Result, TetherError};
use crate::platform::{
    FirewallStatus, NetworkInterfaceInfo, OsKind, PermissionHint, PlatformAdapter, ProxyPresence,
};

/// Reserved Windows platform adapter stub for Phase 2 cross-platform expansion.
pub struct WindowsPlatform;

impl PlatformAdapter for WindowsPlatform {
    fn os_kind(&self) -> OsKind {
        OsKind::Windows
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
        Vec::new()
    }

    fn route_interface_for(&self, _dest: Ipv4Addr) -> Option<String> {
        None
    }

    fn detect_proxy(&self) -> ProxyPresence {
        ProxyPresence {
            detected: false,
            name: None,
            fake_ip_interface: None,
            fake_ip_addr: None,
        }
    }

    fn rustdesk_config_dir(&self) -> Option<PathBuf> {
        dirs::config_dir().map(|c| c.join("RustDesk/config"))
    }

    fn rustdesk_binary_path(&self) -> Option<PathBuf> {
        let p = PathBuf::from(r"C:\Program Files\RustDesk\rustdesk.exe");
        p.exists().then_some(p)
    }

    fn launch_rustdesk_connect(&self, _target: &str) -> Result<()> {
        Err(TetherError::Platform(
            "Windows RustDesk launch is reserved for Phase 2".into(),
        ))
    }

    fn check_firewall_21118(&self) -> FirewallStatus {
        FirewallStatus {
            enabled: None,
            port_21118_note: "Windows firewall check is reserved for Phase 2".into(),
        }
    }

    fn check_permissions(&self) -> Vec<PermissionHint> {
        Vec::new()
    }

    fn render_service_manifest(
        &self,
        service_name: &str,
        easytier_bin: &str,
        config_path: &str,
        rpc_portal: &str,
        _log_dir: &str,
    ) -> String {
        format!("sc create {service_name} binPath= \"\\\"{easytier_bin}\\\" -c \\\"{config_path}\\\" --rpc-portal {rpc_portal}\" start= auto")
    }
}
