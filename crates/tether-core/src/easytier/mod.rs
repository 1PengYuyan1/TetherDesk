use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::{TetherConfig, ASSIST_HELPER_IP, ASSIST_TARGET_IP, PROTECTED_RPC_PORT};
use crate::error::{Result, TetherError};
use crate::platform::current_platform;

const EASYTIER_RELEASES_API: &str =
    "https://api.github.com/repos/EasyTier/EasyTier/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EasyTierBinaries {
    pub core: PathBuf,
    pub cli: PathBuf,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshPeerInfo {
    pub hostname: String,
    pub ipv4: String,
    pub cidr: String,
    pub cost: String,
    pub lat_ms: String,
    pub loss_rate: String,
    pub tunnel_proto: String,
    pub nat_type: String,
    pub version: String,
    pub is_local: bool,
    pub is_public_server: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalNodeStatus {
    pub running: bool,
    pub rpc_portal: String,
    pub ipv4_addr: Option<String>,
    pub hostname: Option<String>,
    pub version: Option<String>,
    pub peer_count: usize,
    pub pid: Option<u32>,
    pub no_tun: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortForwardEntry {
    pub proto: String,
    pub bind_addr: String,
    pub dst_addr: String,
}

/// Locates `easytier-core` and `easytier-cli` in `~/.tetherdesk/bin` first, then standard PATH/system locations.
pub fn find_binaries(cfg: &TetherConfig) -> Option<EasyTierBinaries> {
    let bin_dir = cfg.bin_dir();
    let local_core = bin_dir.join(exe_name("easytier-core"));
    let local_cli = bin_dir.join(exe_name("easytier-cli"));
    if local_core.exists() && local_cli.exists() {
        let version = query_binary_version(&local_core);
        return Some(EasyTierBinaries {
            core: local_core,
            cli: local_cli,
            version,
        });
    }

    let core = find_in_system_paths("easytier-core")?;
    let cli = find_in_system_paths("easytier-cli")?;
    let version = query_binary_version(&core);
    Some(EasyTierBinaries { core, cli, version })
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

fn find_in_system_paths(name: &str) -> Option<PathBuf> {
    let target = exe_name(name);
    for dir in ["/usr/local/bin", "/opt/homebrew/bin", "/usr/bin"] {
        let p = Path::new(dir).join(&target);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let p = dir.join(&target);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

pub fn query_binary_version(bin: &Path) -> Option<String> {
    let out = Command::new(bin).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Ensures `easytier-core` and `easytier-cli` are available; if missing, downloads them directly
/// from official EasyTier GitHub Releases (no 3rd-party mirrors, respects system proxy env vars).
pub async fn ensure_binaries(cfg: &TetherConfig) -> Result<EasyTierBinaries> {
    if let Some(bins) = find_binaries(cfg) {
        return Ok(bins);
    }
    download_official_binaries(&cfg.bin_dir()).await
}

/// Downloads official `easytier-core` and `easytier-cli` from GitHub Releases into `dest_dir`.
pub async fn download_official_binaries(dest_dir: &Path) -> Result<EasyTierBinaries> {
    let platform = current_platform();
    let asset_prefix = platform.easytier_asset_prefix()?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent("TetherDesk/0.1")
        .build()?;

    let release: serde_json::Value = client
        .get(EASYTIER_RELEASES_API)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let assets = release
        .get("assets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| TetherError::EasyTier("GitHub release response missing assets".into()))?;

    let asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|n| n.as_str())
                .map(|name| name.starts_with(&asset_prefix) && name.ends_with(".zip"))
                .unwrap_or(false)
        })
        .ok_or_else(|| {
            TetherError::EasyTier(format!(
                "no official EasyTier release archive matching `{asset_prefix}-*.zip`"
            ))
        })?;

    let download_url = asset
        .get("browser_download_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| {
            TetherError::EasyTier("release asset missing browser_download_url".into())
        })?;

    let expected_digest = asset
        .get("digest")
        .and_then(|d| d.as_str())
        .and_then(|s| s.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase);

    let zip_bytes = client
        .get(download_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    if let Some(expected) = expected_digest {
        let actual = hex::encode(Sha256::digest(&zip_bytes));
        if actual != expected {
            return Err(TetherError::EasyTier(format!(
                "SHA256 integrity check failed for EasyTier archive (expected {expected}, got {actual})"
            )));
        }
    }

    fs::create_dir_all(dest_dir).map_err(|e| TetherError::file_io(dest_dir, e))?;

    let cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| TetherError::EasyTier(format!("failed to open EasyTier zip: {e}")))?;

    let core_name = exe_name("easytier-core");
    let cli_name = exe_name("easytier-cli");
    let mut extracted_core = None;
    let mut extracted_cli = None;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| TetherError::EasyTier(format!("zip entry error: {e}")))?;
        let file_name = Path::new(entry.name())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if file_name == core_name || file_name == cli_name {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            let out_path = dest_dir.join(&file_name);
            fs::write(&out_path, &buf).map_err(|e| TetherError::file_io(&out_path, e))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&out_path, fs::Permissions::from_mode(0o755))
                    .map_err(|e| TetherError::file_io(&out_path, e))?;
            }
            if file_name == core_name {
                extracted_core = Some(out_path);
            } else {
                extracted_cli = Some(out_path);
            }
        }
    }

    let core = extracted_core
        .ok_or_else(|| TetherError::EasyTier("archive did not contain easytier-core".into()))?;
    let cli = extracted_cli
        .ok_or_else(|| TetherError::EasyTier("archive did not contain easytier-cli".into()))?;
    let version = query_binary_version(&core);

    Ok(EasyTierBinaries { core, cli, version })
}

pub fn pid_file_path(cfg: &TetherConfig) -> PathBuf {
    cfg.run_dir().join("easytier.pid")
}

pub fn read_managed_pid(cfg: &TetherConfig) -> Option<u32> {
    let path = pid_file_path(cfg);
    let raw = fs::read_to_string(path).ok()?;
    let pid: u32 = raw.trim().parse().ok()?;
    if process_exists(pid) {
        Some(pid)
    } else {
        None
    }
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn process_exists(_pid: u32) -> bool {
    false
}

/// Writes `easytier.toml` (guarded by `validate_isolation`) and starts the isolated `easytier-core`
/// background process. If `no_tun` is true, runs in userspace without creating a TUN interface.
pub async fn start_mesh_daemon(cfg: &TetherConfig, no_tun: bool) -> Result<u32> {
    cfg.validate_isolation()?;
    let bins = ensure_binaries(cfg).await?;

    // Stop any previously managed TetherDesk process (never touches system production EasyTier!)
    let _ = stop_mesh_daemon(cfg);

    let et_toml = cfg.render_easytier_toml()?;
    let et_path = cfg.easytier_config_path();
    crate::config::atomic_write_private(&et_path, et_toml.as_bytes())?;

    fs::create_dir_all(cfg.run_dir()).map_err(|e| TetherError::file_io(cfg.run_dir(), e))?;
    fs::create_dir_all(cfg.log_dir()).map_err(|e| TetherError::file_io(cfg.log_dir(), e))?;

    let log_path = cfg.log_dir().join("easytier.log");
    let log_file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| TetherError::file_io(&log_path, e))?;
    let err_file = log_file
        .try_clone()
        .map_err(|e| TetherError::file_io(&log_path, e))?;

    let mut cmd = Command::new(&bins.core);
    cmd.arg("-c")
        .arg(&et_path)
        .arg("--rpc-portal")
        .arg(cfg.rpc_portal());
    if no_tun {
        cmd.arg("--no-tun");
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(err_file));

    let child = cmd.spawn().map_err(|e| {
        TetherError::EasyTier(format!("failed to spawn `{}`: {e}", bins.core.display()))
    })?;
    let pid = child.id();
    fs::write(pid_file_path(cfg), pid.to_string())
        .map_err(|e| TetherError::file_io(pid_file_path(cfg), e))?;

    // Wait briefly for the isolated RPC portal to come online.
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if query_node_status(cfg).running {
            return Ok(pid);
        }
        if !process_exists(pid) {
            let tail = read_log_tail(&log_path, 20);
            return Err(TetherError::EasyTier(format!(
                "easytier-core exited early (check permissions if TUN mode needs root, or pass `--no-tun` / `--no-service`). Log:\n{tail}"
            )));
        }
    }

    Ok(pid)
}

/// Stops ONLY the TetherDesk-managed PID recorded in `~/.tetherdesk/run/easytier.pid`.
pub fn stop_mesh_daemon(cfg: &TetherConfig) -> Result<bool> {
    cfg.validate_isolation()?;
    let pid_path = pid_file_path(cfg);
    let Some(pid) = read_managed_pid(cfg) else {
        let _ = fs::remove_file(&pid_path);
        return Ok(false);
    };

    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
        for _ in 0..10 {
            if !process_exists(pid) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if process_exists(pid) {
            let _ = Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .status();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .status();
    }
    let _ = fs::remove_file(&pid_path);
    Ok(true)
}

fn read_log_tail(path: &Path, lines: usize) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let all: Vec<&str> = content.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

/// Queries live peer list from the configured EasyTier instance's RPC portal (`-o json`).
pub fn query_peers(cfg: &TetherConfig) -> Result<Vec<MeshPeerInfo>> {
    cfg.validate_isolation()?;
    let bins = find_binaries(cfg).ok_or_else(|| {
        TetherError::EasyTier("easytier-cli not found; run `tether init` or `tether join`".into())
    })?;
    query_peers_at_rpc(&bins.cli, &cfg.rpc_portal())
}

pub fn query_peers_at_rpc(cli_bin: &Path, rpc_portal: &str) -> Result<Vec<MeshPeerInfo>> {
    let out = Command::new(cli_bin)
        .args(["-p", rpc_portal, "-o", "json", "peer"])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to execute easytier-cli: {e}")))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli peer query failed on {rpc_portal}: {stderr}"
        )));
    }

    parse_easytier_peers_json(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_easytier_peers_json(raw: &str) -> Result<Vec<MeshPeerInfo>> {
    let arr: Vec<serde_json::Value> = serde_json::from_str(raw)?;
    let mut peers = Vec::with_capacity(arr.len());

    for item in arr {
        let hostname = item
            .get("hostname")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let ipv4 = item
            .get("ipv4")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let cidr = item
            .get("cidr")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let cost = item
            .get("cost")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let lat_ms = item
            .get("lat_ms")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let loss_rate = item
            .get("loss_rate")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let tunnel_proto = item
            .get("tunnel_proto")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let nat_type = item
            .get("nat_type")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let version = item
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();

        let is_local = cost.eq_ignore_ascii_case("local");
        let is_public_server = ipv4.is_empty() || hostname.starts_with("PublicServer_");

        peers.push(MeshPeerInfo {
            hostname,
            ipv4,
            cidr,
            cost,
            lat_ms,
            loss_rate,
            tunnel_proto,
            nat_type,
            version,
            is_local,
            is_public_server,
        });
    }

    Ok(peers)
}

/// Queries local node status from the configured EasyTier RPC portal (non-throwing, returns `running: false` if offline).
pub fn query_node_status(cfg: &TetherConfig) -> LocalNodeStatus {
    let rpc = cfg.rpc_portal();
    let pid = read_managed_pid(cfg);
    let Some(bins) = find_binaries(cfg) else {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    };

    let Ok(out) = Command::new(&bins.cli)
        .args(["-p", &rpc, "-o", "json", "node"])
        .output()
    else {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    };

    if !out.status.success() {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    }

    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let peers = query_peers_at_rpc(&bins.cli, &rpc).unwrap_or_default();
    let mesh_peers = peers
        .iter()
        .filter(|p| !p.is_public_server && !p.is_local)
        .count();
    let no_tun = val
        .get("config")
        .and_then(|v| v.as_str())
        .map(|s| s.contains("no_tun = true"))
        .unwrap_or(false);

    LocalNodeStatus {
        running: true,
        rpc_portal: rpc,
        ipv4_addr: val
            .get("ipv4_addr")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from),
        hostname: val
            .get("hostname")
            .and_then(|v| v.as_str())
            .map(String::from),
        version: val
            .get("version")
            .and_then(|v| v.as_str())
            .map(String::from),
        peer_count: mesh_peers,
        pid,
        no_tun,
    }
}

/// Lists active EasyTier dynamic port-forward rules from the configured RPC portal.
pub fn list_port_forwards(cfg: &TetherConfig) -> Result<Vec<PortForwardEntry>> {
    cfg.validate_isolation()?;
    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let out = Command::new(&bins.cli)
        .args([
            "-p",
            &cfg.rpc_portal(),
            "-o",
            "json",
            "port-forward",
            "list",
        ])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to query port-forwards: {e}")))?;
    if !out.status.success() {
        return Ok(Vec::new());
    }
    Ok(parse_port_forward_json(&String::from_utf8_lossy(
        &out.stdout,
    )))
}

pub fn parse_port_forward_json(raw: &str) -> Vec<PortForwardEntry> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(cfgs) = val.get("cfgs").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in cfgs {
        let proto = match item.get("socket_type").or_else(|| item.get("proto")) {
            Some(v) if v.as_u64() == Some(0) => "tcp".to_string(),
            Some(v) if v.as_u64() == Some(1) => "udp".to_string(),
            Some(v) => v.as_str().unwrap_or("tcp").to_ascii_lowercase(),
            None => "tcp".to_string(),
        };
        let bind_addr = extract_addr_field(item.get("bind_addr"));
        let dst_addr = extract_addr_field(item.get("dst_addr"));
        if let (Some(b), Some(d)) = (bind_addr, dst_addr) {
            out.push(PortForwardEntry {
                proto,
                bind_addr: b,
                dst_addr: d,
            });
        }
    }
    out
}

fn extract_addr_field(val: Option<&serde_json::Value>) -> Option<String> {
    let v = val?;
    if let Some(s) = v.as_str() {
        return Some(s.to_string());
    }
    // EasyTier v2.6.4 encodes SocketAddr as {"port": 21299, "ip": {"Ipv4": {"addr": 2130706433}}}
    let port = v.get("port").and_then(|p| p.as_u64())?;
    if let Some(v4_num) = v
        .pointer("/ip/Ipv4/addr")
        .or_else(|| v.pointer("/addr/v4/addr"))
        .or_else(|| v.pointer("/v4/addr"))
        .and_then(|a| a.as_u64())
    {
        let ip = std::net::Ipv4Addr::from(v4_num as u32);
        return Some(format!("{ip}:{port}"));
    }
    None
}

/// Computes a deterministic preferred local loopback port for a remote mesh IP & service port,
/// e.g. `10.127.x.2:21118` -> `21202`, `10.127.x.2:22` -> `22102`.
pub fn preferred_forward_port(remote_ip: &str, remote_port: u16) -> u16 {
    let last_octet: u16 = remote_ip
        .parse::<std::net::Ipv4Addr>()
        .map(|ip| u16::from(ip.octets()[3]))
        .unwrap_or(10);
    match remote_port {
        21118 => 21200u16.saturating_add(last_octet),
        22 => 22100u16.saturating_add(last_octet),
        other => 23000u16.saturating_add((other % 1000).saturating_add(last_octet)),
    }
}

/// Idempotently ensures a local TCP loopback forward (`127.0.0.1:<local_port> -> <remote_ip>:<remote_port>`)
/// on the running EasyTier instance. Enables zero-sudo, zero-FlClash-conflict RustDesk & SSH even in `--no-tun` Mesh mode!
pub fn ensure_port_forward(
    cfg: &TetherConfig,
    remote_ip: &str,
    remote_port: u16,
) -> Result<(String, u16)> {
    cfg.validate_isolation()?;
    let target = format!("{remote_ip}:{remote_port}");

    if let Ok(existing) = list_port_forwards(cfg) {
        if let Some(hit) = existing
            .into_iter()
            .find(|e| e.dst_addr == target && e.bind_addr.starts_with("127.0.0.1:"))
        {
            if let Some(p) = hit
                .bind_addr
                .rsplit(':')
                .next()
                .and_then(|s| s.parse::<u16>().ok())
            {
                return Ok((hit.bind_addr, p));
            }
        }
    }

    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let preferred = preferred_forward_port(remote_ip, remote_port);
    let local_port = pick_free_local_port(preferred);
    let bind = format!("127.0.0.1:{local_port}");

    let out = Command::new(&bins.cli)
        .args([
            "-p",
            &cfg.rpc_portal(),
            "port-forward",
            "add",
            "tcp",
            &bind,
            &target,
        ])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to add port-forward: {e}")))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli port-forward add {bind} -> {target} failed: {stderr}"
        )));
    }

    Ok((bind, local_port))
}

/// Configuration for an ephemeral zero-TUN (`--no-tun` + `--port-forward`) Assist tunnel.
#[derive(Debug, Clone)]
pub struct AssistTunnelSpec {
    pub network_name: String,
    pub network_secret: String,
    pub peers: Vec<String>,
    pub is_helper: bool,
    pub local_forward_port: u16,
    pub target_rustdesk_port: u16,
    pub rpc_port: u16,
}

/// RAII guard for an ephemeral `--no-tun` Assist process. Automatically terminates the tunnel on Drop.
pub struct AssistSessionGuard {
    child: Option<Child>,
    pub rpc_portal: String,
    pub local_bind: Option<String>,
    pub cli_bin: PathBuf,
}

impl AssistSessionGuard {
    pub async fn spawn(cfg: &TetherConfig, spec: &AssistTunnelSpec) -> Result<Self> {
        if spec.rpc_port == PROTECTED_RPC_PORT {
            return Err(TetherError::IsolationViolation(
                "assist rpc_port cannot collide with protected 15888".into(),
            ));
        }
        let bins = ensure_binaries(cfg).await?;
        let rpc_portal = format!("127.0.0.1:{}", spec.rpc_port);
        let instance_name = format!("tether-assist-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let vip = if spec.is_helper {
            format!("{ASSIST_HELPER_IP}/24")
        } else {
            format!("{ASSIST_TARGET_IP}/24")
        };

        let mut cmd = Command::new(&bins.core);
        cmd.args([
            "--no-tun",
            "--instance-name",
            &instance_name,
            "--rpc-portal",
            &rpc_portal,
            "--ipv4",
            &vip,
            "--network-name",
            &spec.network_name,
            "--network-secret",
            &spec.network_secret,
            "--listeners",
            "tcp://0.0.0.0:0",
            "udp://0.0.0.0:0",
            "--relay-network-whitelist",
            "",
        ]);

        for peer in &spec.peers {
            cmd.arg("-p").arg(peer);
        }

        let local_bind = if spec.is_helper {
            let bind = format!("127.0.0.1:{}", spec.local_forward_port);
            let fwd = format!(
                "tcp://{bind}/{ASSIST_TARGET_IP}:{}",
                spec.target_rustdesk_port
            );
            cmd.arg("--port-forward").arg(fwd);
            Some(bind)
        } else {
            // Expose localhost:21118 on the target so the helper's port-forward reaches RustDesk
            // even under `--no-tun` (smoltcp userspace proxy maps target VIP -> localhost).
            None
        };

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|e| {
            TetherError::EasyTier(format!("failed to spawn assist easytier-core: {e}"))
        })?;

        // Wait briefly for assist RPC portal readiness
        let guard = Self {
            child: Some(child),
            rpc_portal: rpc_portal.clone(),
            local_bind,
            cli_bin: bins.cli,
        };

        for _ in 0..16 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if query_peers_at_rpc(&guard.cli_bin, &guard.rpc_portal).is_ok() {
                break;
            }
        }

        Ok(guard)
    }

    pub fn peers(&self) -> Result<Vec<MeshPeerInfo>> {
        query_peers_at_rpc(&self.cli_bin, &self.rpc_portal)
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for AssistSessionGuard {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Picks an unused local TCP port starting at `preferred` (fallback ephemeral).
pub fn pick_free_local_port(preferred: u16) -> u16 {
    if std::net::TcpListener::bind(("127.0.0.1", preferred)).is_ok() {
        return preferred;
    }
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(preferred.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_easytier_peer_json_format() {
        let sample = r#"[
          {
            "cidr": "10.127.42.1/24",
            "ipv4": "10.127.42.1",
            "hostname": "macbook",
            "cost": "Local",
            "lat_ms": "-",
            "loss_rate": "-",
            "tunnel_proto": "-",
            "nat_type": "PortRestricted",
            "version": "2.6.4-8428a89d"
          },
          {
            "cidr": "10.127.42.2/24",
            "ipv4": "10.127.42.2",
            "hostname": "ubuntu-pc",
            "cost": "p2p",
            "lat_ms": "18.40",
            "loss_rate": "0.0%",
            "tunnel_proto": "udp",
            "nat_type": "PortRestricted",
            "version": "2.6.4-8428a89d"
          },
          {
            "cidr": "",
            "ipv4": "",
            "hostname": "PublicServer_Node1",
            "cost": "p2p",
            "lat_ms": "32.10",
            "loss_rate": "0.0%",
            "tunnel_proto": "tcp",
            "nat_type": "Symmetric",
            "version": "2.4.5"
          }
        ]"#;
        let peers = parse_easytier_peers_json(sample).unwrap();
        assert_eq!(peers.len(), 3);
        assert!(peers[0].is_local);
        assert!(!peers[1].is_local && !peers[1].is_public_server);
        assert_eq!(peers[1].cost, "p2p");
        assert!(peers[2].is_public_server);
    }

    #[test]
    fn default_assist_rpc_never_collides_with_protected() {
        assert_ne!(crate::config::DEFAULT_ASSIST_RPC_PORT, PROTECTED_RPC_PORT);
    }

    #[test]
    fn parses_live_easytier_port_forward_json() {
        let sample = r#"{
          "cfgs": [
            {
              "bind_addr": { "port": 21299, "ip": { "Ipv4": { "addr": 2130706433 } } },
              "dst_addr":  { "port": 21118, "ip": { "Ipv4": { "addr": 176159490 } } },
              "socket_type": 0
            }
          ]
        }"#;
        let list = parse_port_forward_json(sample);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].proto, "tcp");
        assert_eq!(list[0].bind_addr, "127.0.0.1:21299");
        assert_eq!(list[0].dst_addr, "10.127.251.2:21118");
    }
}
