pub mod linux;
pub mod macos;
pub mod windows;

use std::net::Ipv4Addr;
use std::path::PathBuf;

use ipnet::Ipv4Net;
use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsKind {
    MacOs,
    Linux,
    Windows,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub ipv4: Ipv4Addr,
    pub cidr: Option<Ipv4Net>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyPresence {
    pub detected: bool,
    pub name: Option<String>,
    pub fake_ip_interface: Option<String>,
    pub fake_ip_addr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionHint {
    pub area: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallStatus {
    pub enabled: Option<bool>,
    pub port_21118_note: String,
}

/// Cross-platform OS abstraction trait (implemented for macOS, Linux, and Windows).
pub trait PlatformAdapter: Send + Sync {
    fn os_kind(&self) -> OsKind;

    /// Returns a stable per-machine identifier (e.g. IOPlatformUUID / /etc/machine-id / MachineGuid)
    /// used to prevent deterministic IP collisions between devices sharing the same hostname.
    fn machine_fingerprint(&self) -> Option<String> {
        None
    }

    /// Returns the official EasyTier GitHub release asset prefix, e.g. `easytier-macos-aarch64`.
    fn easytier_asset_prefix(&self) -> Result<String>;

    /// Lists active IPv4 network interfaces on the host.
    fn list_ipv4_interfaces(&self) -> Vec<NetworkInterfaceInfo>;

    /// Checks which local route / interface is currently selected for a destination IPv4.
    fn route_interface_for(&self, dest: Ipv4Addr) -> Option<String>;

    /// Detects FlClash / Clash / Mihomo TUN and Fake-IP (`198.18.0.0/15`).
    fn detect_proxy(&self) -> ProxyPresence;

    /// Locates the user's RustDesk config directory (`RustDesk2.toml`, etc.).
    fn rustdesk_config_dir(&self) -> Option<PathBuf>;

    /// Locates the RustDesk application or binary path.
    fn rustdesk_binary_path(&self) -> Option<PathBuf>;

    /// Launches RustDesk GUI connecting directly to `target` (e.g. `10.127.42.2` or `127.0.0.1:21128`).
    fn launch_rustdesk_connect(&self, target: &str) -> Result<()>;

    /// Checks OS firewall status relevant to port 21118.
    fn check_firewall_21118(&self) -> FirewallStatus;

    /// Checks OS-specific permission caveats (Wayland unattended prompts / macOS Screen Recording).
    fn check_permissions(&self) -> Vec<PermissionHint>;

    /// Renders a service unit / LaunchDaemon plist for isolated or system service installation.
    fn render_service_manifest(
        &self,
        service_name: &str,
        easytier_bin: &str,
        config_path: &str,
        rpc_portal: &str,
        log_dir: &str,
    ) -> String;
}

pub fn current_platform() -> Box<dyn PlatformAdapter> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsPlatform)
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxPlatform)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsPlatform)
    }
}

/// Extracts all occupied IPv4 subnets on the local machine for safe CIDR allocation.
pub fn occupied_ipv4_subnets() -> Vec<Ipv4Net> {
    current_platform()
        .list_ipv4_interfaces()
        .into_iter()
        .filter_map(|iface| iface.cidr)
        .collect()
}
