use std::collections::HashSet;
use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use ipnet::Ipv4Net;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::error::{Result, TetherError};

/// Production EasyTier resources that `RuntimeMode::Isolated` MUST NEVER touch.
pub const PROTECTED_SYSTEM_DIR: &str = "/etc/easytier";
pub const PROTECTED_INSTANCE_NAME: &str = "default";
pub const PROTECTED_RPC_PORT: u16 = 15888;
pub const PROTECTED_LISTENER_PORTS: &[u16] = &[11010, 11011];
pub const PROTECTED_SUBNET: &str = "10.126.126.0/24";
pub const PROTECTED_SERVICES: &[&str] = &["com.easytier.core", "easytier.service", "easytier"];

/// Default isolated ports & names (safely separated from production EasyTier).
pub const DEFAULT_ISOLATED_INSTANCE: &str = "tetherdesk";
pub const DEFAULT_ISOLATED_RPC_PORT: u16 = 15899;
pub const DEFAULT_ISOLATED_LISTENER_PORT: u16 = 11110;
pub const DEFAULT_ISOLATED_WG_PORT: u16 = 11111;

/// Assist ephemeral session ports & subnet (also isolated from both system & mesh).
pub const DEFAULT_ASSIST_RPC_PORT: u16 = 15909;
pub const DEFAULT_ASSIST_SUBNET: &str = "10.127.250.0/24";
pub const ASSIST_HELPER_IP: &str = "10.127.250.1";
pub const ASSIST_TARGET_IP: &str = "10.127.250.2";
pub const DEFAULT_ASSIST_LOCAL_FORWARD_PORT: u16 = 21128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeMode {
    #[default]
    Isolated,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub network_name: String,
    pub network_secret: String,
    /// CIDR for this TetherDesk virtual mesh (e.g. `10.127.42.0/24`).
    pub subnet: String,
    /// Whether this node requests its virtual IP via EasyTier DHCP.
    /// Note: The `init` seed node always pins `.1` (unless `--ip` overrides) so EasyTier DHCP
    /// stays inside `subnet` instead of falling back to EasyTier's default `10.126.126.0/24`.
    pub dhcp: bool,
    /// Optional fixed virtual IPv4 address (e.g. `10.127.42.1`).
    pub fixed_ip: Option<String>,
    /// Public bootstrap / rendezvous peers (e.g. `tcp://host:11010`).
    pub peers: Vec<String>,
    /// Optional human-friendly label for this network.
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TetherConfig {
    pub runtime_mode: RuntimeMode,
    pub data_dir: PathBuf,
    pub instance_name: String,
    pub rpc_port: u16,
    pub listener_port: u16,
    pub wg_port: u16,
    pub hostname: String,
    pub service_name: String,
    pub network: Option<NetworkConfig>,
}

impl TetherConfig {
    /// Returns the default data directory (`$TETHERDESK_HOME` or `~/.tetherdesk`).
    pub fn default_data_dir() -> Result<PathBuf> {
        if let Ok(custom) = std::env::var("TETHERDESK_HOME") {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return Ok(PathBuf::from(trimmed));
            }
        }
        let home = dirs::home_dir()
            .ok_or_else(|| TetherError::Config("cannot determine user home directory".into()))?;
        Ok(home.join(".tetherdesk"))
    }

    pub fn default_service_name(mode: RuntimeMode) -> String {
        match mode {
            RuntimeMode::Isolated => {
                if cfg!(target_os = "macos") {
                    "com.tetherdesk.core".to_string()
                } else {
                    "tetherdesk.service".to_string()
                }
            }
            RuntimeMode::System => {
                if cfg!(target_os = "macos") {
                    "com.easytier.core".to_string()
                } else {
                    "easytier.service".to_string()
                }
            }
        }
    }

    pub fn new_isolated(data_dir: Option<PathBuf>) -> Result<Self> {
        let dir = match data_dir {
            Some(d) => d,
            None => Self::default_data_dir()?,
        };
        let host = hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .unwrap_or_else(|| "tether-node".to_string());
        let cfg = Self {
            runtime_mode: RuntimeMode::Isolated,
            data_dir: dir,
            instance_name: DEFAULT_ISOLATED_INSTANCE.to_string(),
            rpc_port: DEFAULT_ISOLATED_RPC_PORT,
            listener_port: DEFAULT_ISOLATED_LISTENER_PORT,
            wg_port: DEFAULT_ISOLATED_WG_PORT,
            hostname: sanitize_hostname(&host),
            service_name: Self::default_service_name(RuntimeMode::Isolated),
            network: None,
        };
        cfg.validate_isolation()?;
        Ok(cfg)
    }

    pub fn config_path(&self) -> PathBuf {
        self.data_dir.join("config.toml")
    }

    pub fn easytier_config_path(&self) -> PathBuf {
        match self.runtime_mode {
            RuntimeMode::Isolated => self.data_dir.join("easytier.toml"),
            RuntimeMode::System => PathBuf::from(PROTECTED_SYSTEM_DIR).join("config.toml"),
        }
    }

    pub fn bin_dir(&self) -> PathBuf {
        self.data_dir.join("bin")
    }

    pub fn run_dir(&self) -> PathBuf {
        self.data_dir.join("run")
    }

    pub fn log_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    pub fn rpc_portal(&self) -> String {
        format!("127.0.0.1:{}", self.rpc_port)
    }

    /// Loads config from `~/.tetherdesk/config.toml` (or `TETHERDESK_HOME`), or returns a fresh
    /// default isolated config if not yet initialized.
    pub fn load_or_default() -> Result<Self> {
        let dir = Self::default_data_dir()?;
        Self::load_from_dir(&dir)
    }

    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        let path = dir.join("config.toml");
        if !path.exists() {
            return Self::new_isolated(Some(dir.to_path_buf()));
        }
        let raw = fs::read_to_string(&path).map_err(|e| TetherError::file_io(&path, e))?;
        let mut cfg: TetherConfig = toml::from_str(&raw)?;
        cfg.data_dir = dir.to_path_buf();
        cfg.validate_isolation()?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        self.validate_isolation()?;
        fs::create_dir_all(&self.data_dir).map_err(|e| TetherError::file_io(&self.data_dir, e))?;
        let path = self.config_path();
        let content = toml::to_string_pretty(self)?;
        atomic_write_private(&path, content.as_bytes())?;
        Ok(())
    }

    /// Hard isolation guard: prevents `Isolated` mode from ever colliding with production
    /// EasyTier paths, ports, services, instance name, or `10.126.126.0/24`.
    pub fn validate_isolation(&self) -> Result<()> {
        if self.runtime_mode != RuntimeMode::Isolated {
            return Ok(());
        }

        let protected_dir = Path::new(PROTECTED_SYSTEM_DIR);
        if self.data_dir == protected_dir || self.data_dir.starts_with(protected_dir) {
            return Err(TetherError::IsolationViolation(format!(
                "isolated data_dir `{}` overlaps protected `{}`",
                self.data_dir.display(),
                PROTECTED_SYSTEM_DIR
            )));
        }

        if self
            .instance_name
            .eq_ignore_ascii_case(PROTECTED_INSTANCE_NAME)
        {
            return Err(TetherError::IsolationViolation(format!(
                "isolated instance_name cannot be `{PROTECTED_INSTANCE_NAME}`"
            )));
        }

        if self.rpc_port == PROTECTED_RPC_PORT {
            return Err(TetherError::IsolationViolation(format!(
                "isolated rpc_port cannot be {PROTECTED_RPC_PORT}"
            )));
        }

        for p in [self.listener_port, self.wg_port] {
            if PROTECTED_LISTENER_PORTS.contains(&p) {
                return Err(TetherError::IsolationViolation(format!(
                    "isolated listener port {p} collides with protected ports {PROTECTED_LISTENER_PORTS:?}"
                )));
            }
        }

        if PROTECTED_SERVICES
            .iter()
            .any(|s| self.service_name.eq_ignore_ascii_case(s))
        {
            return Err(TetherError::IsolationViolation(format!(
                "isolated service_name `{}` collides with protected production service",
                self.service_name
            )));
        }

        if let Some(net) = &self.network {
            let parsed_net: Ipv4Net = net.subnet.parse().map_err(|e| {
                TetherError::Config(format!("invalid subnet `{}`: {e}", net.subnet))
            })?;
            let protected_net: Ipv4Net = PROTECTED_SUBNET.parse().expect("valid const subnet");
            if subnets_overlap(parsed_net, protected_net) {
                return Err(TetherError::IsolationViolation(format!(
                    "isolated subnet `{}` overlaps protected `{PROTECTED_SUBNET}`",
                    net.subnet
                )));
            }
            if let Some(ip_str) = &net.fixed_ip {
                let ip: Ipv4Addr = ip_str.parse().map_err(|e| {
                    TetherError::Config(format!("invalid fixed_ip `{ip_str}`: {e}"))
                })?;
                if protected_net.contains(&ip) {
                    return Err(TetherError::IsolationViolation(format!(
                        "isolated fixed_ip `{ip}` falls inside protected `{PROTECTED_SUBNET}`"
                    )));
                }
                if !parsed_net.contains(&ip) {
                    return Err(TetherError::Config(format!(
                        "fixed_ip `{ip}` is outside configured subnet `{}`",
                        net.subnet
                    )));
                }
            }
        }

        Ok(())
    }

    /// Generates an EasyTier v2.6.4 compatible TOML configuration for this node.
    pub fn render_easytier_toml(&self) -> Result<String> {
        self.validate_isolation()?;
        let net = self.network.as_ref().ok_or_else(|| {
            TetherError::Config(
                "no network configured; run `tether init` or `tether join` first".into(),
            )
        })?;

        let mut out = String::new();
        out.push_str(&format!("hostname = {:?}\n", self.hostname));
        out.push_str(&format!("instance_name = {:?}\n", self.instance_name));
        out.push_str(&format!("rpc_portal = {:?}\n", self.rpc_portal()));

        if let Some(ip) = &net.fixed_ip {
            let parsed_net: Ipv4Net = net.subnet.parse().map_err(|e| {
                TetherError::Config(format!("invalid subnet `{}`: {e}", net.subnet))
            })?;
            out.push_str(&format!("ipv4 = \"{}/{}\"\n", ip, parsed_net.prefix_len()));
            out.push_str("dhcp = false\n");
        } else {
            out.push_str("dhcp = true\n");
        }

        out.push_str(&format!(
            "listeners = [\n    \"tcp://0.0.0.0:{}\",\n    \"udp://0.0.0.0:{}\",\n    \"wg://0.0.0.0:{}\",\n]\n\n",
            self.listener_port, self.listener_port, self.wg_port
        ));

        out.push_str("[network_identity]\n");
        out.push_str(&format!("network_name = {:?}\n", net.network_name));
        out.push_str(&format!("network_secret = {:?}\n\n", net.network_secret));

        for peer in &net.peers {
            out.push_str("[[peer]]\n");
            out.push_str(&format!("uri = {:?}\n\n", peer));
        }

        out.push_str("[flags]\n");
        out.push_str("default_protocol = \"udp\"\n");
        out.push_str("enable_encryption = true\n");
        out.push_str("relay_network_whitelist = \"\"\n");

        Ok(out)
    }
}

pub fn subnets_overlap(a: Ipv4Net, b: Ipv4Net) -> bool {
    a.contains(&b.network()) || b.contains(&a.network())
}

/// Picks a free `10.127.<x>.0/24` subnet that avoids `10.126.126.0/24`, `10.127.250.0/24` (assist),
/// and any occupied local subnets passed in `occupied`.
pub fn pick_free_subnet(occupied: &[Ipv4Net]) -> Result<Ipv4Net> {
    let protected: Ipv4Net = PROTECTED_SUBNET.parse().expect("valid const subnet");
    let assist: Ipv4Net = DEFAULT_ASSIST_SUBNET.parse().expect("valid const subnet");

    let mut forbidden: Vec<Ipv4Net> = Vec::with_capacity(occupied.len() + 2);
    forbidden.push(protected);
    forbidden.push(assist);
    forbidden.extend_from_slice(occupied);

    let mut rng = rand::thread_rng();
    let start: u8 = rng.gen_range(10..240);
    let mut tried = HashSet::new();

    for offset in 0..230u8 {
        let third = 10 + ((start - 10 + offset) % 230);
        if !tried.insert(third) {
            continue;
        }
        let candidate =
            Ipv4Net::new(Ipv4Addr::new(10, 127, third, 0), 24).expect("valid /24 subnet");
        if !forbidden.iter().any(|f| subnets_overlap(*f, candidate)) {
            return Ok(candidate);
        }
    }

    Err(TetherError::Config(
        "could not find a free 10.127.x.0/24 subnet".into(),
    ))
}

/// Returns the first usable host IP (`.1`) of a `/24` or larger subnet.
pub fn first_host_ip(subnet: &str) -> Result<Ipv4Addr> {
    let net: Ipv4Net = subnet
        .parse()
        .map_err(|e| TetherError::Config(format!("invalid subnet `{subnet}`: {e}")))?;
    let octets = net.network().octets();
    let host = Ipv4Addr::new(octets[0], octets[1], octets[2], octets[3].saturating_add(1));
    if !net.contains(&host) {
        return Err(TetherError::Config(format!(
            "subnet `{subnet}` is too small to allocate a host IP"
        )));
    }
    Ok(host)
}

/// Deterministically assigns a non-seed host IP (`.2 .. .250`) inside `subnet` based on hostname,
/// preventing EasyTier DHCP from ever falling back to `10.126.126.1/24` if the seed node restarts.
pub fn deterministic_member_ip(subnet: &str, hostname: &str) -> Result<Ipv4Addr> {
    let net: Ipv4Net = subnet
        .parse()
        .map_err(|e| TetherError::Config(format!("invalid subnet `{subnet}`: {e}")))?;
    let octets = net.network().octets();
    let hash = blake3::hash(hostname.as_bytes());
    let last = 2u8 + (hash.as_bytes()[0] % 248);
    let host = Ipv4Addr::new(octets[0], octets[1], octets[2], last);
    if !net.contains(&host) {
        return Err(TetherError::Config(format!(
            "subnet `{subnet}` cannot allocate member IP `{host}`"
        )));
    }
    Ok(host)
}

pub fn generate_network_credentials(custom_name: Option<&str>) -> (String, String) {
    let mut rng = rand::thread_rng();
    let suffix: [u8; 6] = rng.gen();
    let name = match custom_name {
        Some(n) if !n.trim().is_empty() => {
            format!("{}-{}", sanitize_hostname(n), hex::encode(&suffix[..3]))
        }
        _ => format!("tether-{}", hex::encode(suffix)),
    };
    let secret_bytes: [u8; 24] = rng.gen();
    let secret = base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        secret_bytes,
    );
    (name, secret)
}

pub fn sanitize_hostname(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "tether-node".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

/// Atomically writes bytes to `path` with `0600` permissions on Unix.
pub fn atomic_write_private(path: &Path, data: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| TetherError::Config(format!("invalid path: {}", path.display())))?;
    fs::create_dir_all(parent).map_err(|e| TetherError::file_io(parent, e))?;

    let tmp_name = format!(
        ".{}.tmp.{}",
        path.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("tether"),
        uuid::Uuid::new_v4()
    );
    let tmp_path = parent.join(tmp_name);

    {
        use std::io::Write;
        let mut f = fs::File::create(&tmp_path).map_err(|e| TetherError::file_io(&tmp_path, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            f.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|e| TetherError::file_io(&tmp_path, e))?;
        }
        f.write_all(data)
            .map_err(|e| TetherError::file_io(&tmp_path, e))?;
        f.sync_all()
            .map_err(|e| TetherError::file_io(&tmp_path, e))?;
    }

    fs::rename(&tmp_path, path).map_err(|e| TetherError::file_io(path, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn isolated_config_rejects_protected_resources() {
        let dir = TempDir::new().unwrap();
        let mut cfg = TetherConfig::new_isolated(Some(dir.path().to_path_buf())).unwrap();

        cfg.rpc_port = PROTECTED_RPC_PORT;
        assert!(matches!(
            cfg.validate_isolation(),
            Err(TetherError::IsolationViolation(_))
        ));
        cfg.rpc_port = DEFAULT_ISOLATED_RPC_PORT;

        cfg.listener_port = 11010;
        assert!(matches!(
            cfg.validate_isolation(),
            Err(TetherError::IsolationViolation(_))
        ));
        cfg.listener_port = DEFAULT_ISOLATED_LISTENER_PORT;

        cfg.instance_name = "default".into();
        assert!(matches!(
            cfg.validate_isolation(),
            Err(TetherError::IsolationViolation(_))
        ));
        cfg.instance_name = DEFAULT_ISOLATED_INSTANCE.into();

        cfg.service_name = "com.easytier.core".into();
        assert!(matches!(
            cfg.validate_isolation(),
            Err(TetherError::IsolationViolation(_))
        ));
        cfg.service_name = TetherConfig::default_service_name(RuntimeMode::Isolated);

        cfg.network = Some(NetworkConfig {
            network_name: "net".into(),
            network_secret: "sec".into(),
            subnet: "10.126.126.0/24".into(),
            dhcp: true,
            fixed_ip: None,
            peers: vec!["tcp://example.com:11010".into()],
            display_name: None,
            created_at: Utc::now(),
        });
        assert!(matches!(
            cfg.validate_isolation(),
            Err(TetherError::IsolationViolation(_))
        ));
    }

    #[test]
    fn pick_free_subnet_avoids_occupied_and_protected() {
        let occupied = vec![
            "10.126.126.0/24".parse().unwrap(),
            "10.4.18.0/24".parse().unwrap(),
            "10.127.10.0/24".parse().unwrap(),
        ];
        let picked = pick_free_subnet(&occupied).unwrap();
        assert_eq!(picked.network().octets()[0], 10);
        assert_eq!(picked.network().octets()[1], 127);
        assert_ne!(picked.network().octets()[2], 250);
        assert_ne!(picked.network().octets()[2], 10);
    }

    #[test]
    fn save_load_and_render_easytier_toml_roundtrip() {
        let dir = TempDir::new().unwrap();
        let mut cfg = TetherConfig::new_isolated(Some(dir.path().to_path_buf())).unwrap();
        cfg.network = Some(NetworkConfig {
            network_name: "tether-test-abc".into(),
            network_secret: "supersecret".into(),
            subnet: "10.127.42.0/24".into(),
            dhcp: false,
            fixed_ip: Some("10.127.42.1".into()),
            peers: vec!["tcp://public.easytier.top:11010".into()],
            display_name: Some("lab".into()),
            created_at: Utc::now(),
        });
        cfg.save().unwrap();

        let loaded = TetherConfig::load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.rpc_port, DEFAULT_ISOLATED_RPC_PORT);
        let toml_text = loaded.render_easytier_toml().unwrap();
        assert!(toml_text.contains("enable_encryption = true"));
        assert!(toml_text.contains("127.0.0.1:15899"));
        assert!(toml_text.contains("10.127.42.1/24"));
    }
}
