use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::Command as StdCommand;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::Utc;
use clap::{Args, Parser, Subcommand, ValueEnum};
use comfy_table::{presets::UTF8_FULL_CONDENSED, Attribute, Cell, Color, Table};
use dialoguer::{Confirm, Password};
use owo_colors::OwoColorize;

use tether_core::config::{
    first_host_ip, generate_network_credentials, pick_free_subnet, NetworkConfig, SavedForwardRule,
    TetherConfig, ASSIST_TARGET_IP, DEFAULT_ASSIST_LOCAL_FORWARD_PORT, DEFAULT_ASSIST_RPC_PORT,
    DEFAULT_ASSIST_SUBNET,
};
use tether_core::doctor::{self, CheckSeverity, FixAction};
use tether_core::easytier::{self, AssistSessionGuard, AssistTunnelSpec};
use tether_core::ide::{self, IdeKind};
use tether_core::pack::{self, PackFormat, ScriptOs};
use tether_core::peers;
use tether_core::platform::{current_platform, occupied_ipv4_subnets, OsKind};
use tether_core::rustdesk::{self, RUSTDESK_DIRECT_PORT};
use tether_core::ssh::{self, SshHostEntry};
use tether_core::token::{self, TokenMode, TokenPayload, DEFAULT_ASSIST_TTL_SECS};

#[derive(Parser)]
#[command(
    name = "tether",
    version,
    about = "TetherDesk — Zero-relay-cost encrypted P2P mesh for RustDesk direct IP & SSH/IDE remote dev"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new encrypted TetherDesk P2P mesh network
    Init(InitArgs),
    /// Join an existing TetherDesk mesh using a `tether://v1:...` token
    Join(JoinArgs),
    /// Export a cross-platform join command or double-click bootstrap script (.command / .sh)
    Pack(PackArgs),
    /// Ephemeral zero-privilege (`--no-tun`) remote assistance mode
    Assist(AssistArgs),
    /// List online mesh devices, link quality, RustDesk/SSH reachability, and sync ~/.ssh/config
    List(ListArgs),
    /// Open RustDesk direct-IP session (or SSH with --ssh) to a mesh device
    Open(OpenArgs),
    /// Run 6-pillar read-only network/proxy/codec diagnostics (or interactive --fix)
    Doctor(DoctorArgs),
    /// Manage and refresh public bootstrap/rendezvous peers
    Peers(PeersArgs),
    /// Manage zero-privilege TCP port forwards (Dev Tunnels) to remote mesh devices
    Forward(ForwardArgs),
    /// Manage and switch between multiple saved mesh network profiles
    Profile(ProfileArgs),
    /// Show recent isolated EasyTier kernel logs
    Logs(LogsArgs),
    /// Stop the isolated TetherDesk daemon (never touches system production EasyTier)
    Stop,
}

#[derive(Args)]
struct InitArgs {
    /// Optional human-friendly network name prefix
    #[arg(long)]
    name: Option<String>,
    /// Custom virtual subnet CIDR (default: auto-selected free 10.127.x.0/24 avoiding 10.126.126.0/24)
    #[arg(long)]
    subnet: Option<String>,
    /// Fixed virtual IPv4 for this seed node (default: `.1` of subnet so DHCP peers stay in subnet)
    #[arg(long)]
    ip: Option<String>,
    /// Encrypt the pairing token with a random 6-digit PIN (Argon2id + ChaCha20-Poly1305)
    #[arg(long)]
    pin: bool,
    /// Extra bootstrap/private peer URI(s) to probe and include (e.g. `tcp://my-vps:11010`)
    #[arg(long = "peer")]
    extra_peers: Vec<String>,
    /// Private-only mode: use ONLY `--peer` private nodes and disable all public community relays
    #[arg(long)]
    private_only: bool,
    /// Print a scannable terminal QR code for the pairing token
    #[arg(long)]
    qr: bool,
    /// Run in foreground/user background process without installing system service
    #[arg(long)]
    no_service: bool,
    /// Run EasyTier without creating a TUN interface (requires no root; useful for non-root tests)
    #[arg(long)]
    no_tun: bool,
    /// Do not embed local SSH public key into the pairing token
    #[arg(long)]
    no_ssh_key: bool,
    /// Emit machine-readable JSON summary
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct JoinArgs {
    /// Pairing token (`tether://v1:...`)
    token: String,
    /// Optional fixed virtual IPv4 (defaults to EasyTier DHCP)
    #[arg(long)]
    ip: Option<String>,
    /// 6-digit PIN if the token is PIN-encrypted
    #[arg(long)]
    pin: Option<String>,
    /// Run as user background process without installing a system service
    #[arg(long)]
    no_service: bool,
    /// Run EasyTier without creating a TUN interface (zero-privilege mode)
    #[arg(long)]
    no_tun: bool,
    /// Skip interactive RustDesk direct-server confirmation (still asks for SSH key unless --accept-ssh-key)
    #[arg(long)]
    yes: bool,
    /// Explicitly accept initiator's SSH public key non-interactively
    #[arg(long)]
    accept_ssh_key: bool,
}

#[derive(ValueEnum, Clone, Copy)]
enum CliPackFormat {
    Cmd,
    Script,
}

#[derive(ValueEnum, Clone, Copy)]
enum CliScriptOs {
    Macos,
    Linux,
    Windows,
}

#[derive(Args)]
struct PackArgs {
    /// Output format: one-line command (`cmd`) or executable bootstrap script (`script`)
    #[arg(long, value_enum, default_value_t = CliPackFormat::Cmd)]
    format: CliPackFormat,
    /// Target OS for script format (defaults to current OS)
    #[arg(long, value_enum)]
    os: Option<CliScriptOs>,
    /// Write script/command to a file path (sets +x for script format)
    #[arg(long, short)]
    output: Option<PathBuf>,
    /// Protect exported token with a 6-digit PIN
    #[arg(long)]
    pin: bool,
    /// Optional token expiration time in seconds (default: no expiry for Mesh invites)
    #[arg(long)]
    ttl: Option<u64>,
    /// Also print a scannable terminal QR code for the pairing token
    #[arg(long)]
    qr: bool,
}

#[derive(Args)]
struct AssistArgs {
    #[command(subcommand)]
    action: Option<AssistAction>,
}

#[derive(Subcommand)]
enum AssistAction {
    /// Start hosting a temporary remote assistance session (helper side, --no-tun + --port-forward)
    Host(AssistHostArgs),
    /// Join a remote assistance session (target side, --no-tun, auto-cleanup on exit)
    Join(AssistJoinArgs),
}

#[derive(Args)]
struct AssistHostArgs {
    /// Local port to forward to remote RustDesk 21118 (default: 21128)
    #[arg(long, default_value_t = DEFAULT_ASSIST_LOCAL_FORWARD_PORT)]
    port: u16,
    /// Encrypt assist token with a 6-digit PIN
    #[arg(long)]
    pin: bool,
    /// Also write a double-clickable target assist script (.command / .sh)
    #[arg(long, short)]
    output: Option<PathBuf>,
    /// Target OS for the generated script
    #[arg(long, value_enum)]
    os: Option<CliScriptOs>,
    /// Extra peer URI(s) to probe
    #[arg(long = "peer")]
    extra_peers: Vec<String>,
    /// Assist token & session TTL in seconds (default: 7200 = 2 hours; 0 disables expiry)
    #[arg(long, default_value_t = DEFAULT_ASSIST_TTL_SECS)]
    ttl: u64,
    /// Automatically exit after N seconds (useful for automated verification)
    #[arg(long)]
    timeout: Option<u64>,
    /// Output session metadata as JSON on startup
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct AssistJoinArgs {
    /// Ephemeral assist token (`tether://v1:...`)
    token: String,
    /// PIN if the assist token is encrypted
    #[arg(long)]
    pin: Option<String>,
    /// Automatically exit after N seconds (useful for automated verification)
    #[arg(long)]
    timeout: Option<u64>,
}

#[derive(Args)]
struct ListArgs {
    /// Do not update `~/.ssh/config` managed block
    #[arg(long)]
    no_sync_ssh: bool,
    /// Output JSON instead of a table
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct OpenArgs {
    /// Target hostname, SSH alias (`tether-<host>`), virtual IP, or `127.0.0.1:<port>`
    host: String,
    /// Open SSH terminal instead of RustDesk GUI
    #[arg(long)]
    ssh: bool,
    /// Open Remote-SSH directly in an IDE (`vscode`, `cursor`, or `antigravity`)
    #[arg(long)]
    ide: Option<String>,
    /// Remote workspace directory to open when using `--ide`
    #[arg(long)]
    dir: Option<String>,
    /// Optional SSH username override
    #[arg(long, short)]
    user: Option<String>,
}

#[derive(Args)]
struct ForwardArgs {
    #[command(subcommand)]
    action: ForwardAction,
}

#[derive(Subcommand)]
enum ForwardAction {
    /// List active EasyTier loopback forwards and saved Dev Tunnel rules
    List,
    /// Forward a remote device's TCP port to local `127.0.0.1`
    Add {
        /// Target mesh hostname, SSH alias, or virtual IPv4
        host: String,
        /// Remote TCP port (e.g. 8888 for Jupyter, 3000 for Web, 11434 for Ollama)
        remote_port: u16,
        /// Preferred local loopback port (defaults to an auto-chosen free port)
        #[arg(long)]
        local: Option<u16>,
        /// Optional human-friendly label (e.g. "Jupyter", "Web")
        #[arg(long)]
        label: Option<String>,
    },
    /// Remove an active loopback port forward (e.g. `127.0.0.1:8888`)
    Remove {
        /// Local bind address (`127.0.0.1:<port>`) or bare local port number
        bind: String,
    },
}

#[derive(Args)]
struct ProfileArgs {
    #[command(subcommand)]
    action: ProfileAction,
}

#[derive(Subcommand)]
enum ProfileAction {
    /// List all saved TetherDesk network profiles
    List,
    /// Switch active network profile and reload isolated daemon
    Use {
        /// Profile network_name or display_name
        name: String,
    },
    /// Delete a saved network profile
    Delete {
        /// Profile network_name
        name: String,
    },
}

#[derive(Args)]
struct LogsArgs {
    /// Number of trailing log lines to display
    #[arg(long, short = 'n', default_value_t = 80)]
    lines: usize,
}

#[derive(Args)]
struct DoctorArgs {
    /// Interactively confirm and execute safe remediation actions
    #[arg(long)]
    fix: bool,
    /// Emit structured JSON diagnostic report
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct PeersArgs {
    #[command(subcommand)]
    action: PeersAction,
}

#[derive(Subcommand)]
enum PeersAction {
    /// Fetch public nodes, run Fake-IP-bypass probes, and compute deterministic rendezvous peers
    Refresh {
        /// Write refreshed peers into config and restart isolated EasyTier daemon if running
        #[arg(long)]
        apply: bool,
        /// Extra candidate peer URI(s) to include
        #[arg(long = "peer")]
        extra_peers: Vec<String>,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Init(args) => cmd_init(args).await,
        Commands::Join(args) => cmd_join(args).await,
        Commands::Pack(args) => cmd_pack(args).await,
        Commands::Assist(args) => cmd_assist(args).await,
        Commands::List(args) => cmd_list(args).await,
        Commands::Open(args) => cmd_open(args).await,
        Commands::Doctor(args) => cmd_doctor(args).await,
        Commands::Peers(args) => cmd_peers(args).await,
        Commands::Forward(args) => cmd_forward(args).await,
        Commands::Profile(args) => cmd_profile(args).await,
        Commands::Logs(args) => cmd_logs(args),
        Commands::Stop => cmd_stop(),
    }
}

async fn cmd_init(args: InitArgs) -> Result<()> {
    let mut cfg = TetherConfig::load_or_default()?;
    cfg.validate_isolation()?;

    let (network_name, network_secret) = generate_network_credentials(args.name.as_deref());
    let subnet = match args.subnet {
        Some(s) => s,
        None => {
            let occupied = occupied_ipv4_subnets();
            pick_free_subnet(&occupied)?.to_string()
        }
    };

    // Pin the seed node IP (default `.1` of subnet) so joining DHCP peers automatically
    // inherit this isolated subnet instead of EasyTier's built-in 10.126.126.0/24 default.
    let seed_ip = match args.ip {
        Some(ip) => ip,
        None => first_host_ip(&subnet)?.to_string(),
    };

    let (public_peers, custom_peers) = if args.private_only {
        if args.extra_peers.is_empty() {
            bail!(
                "--private-only requires at least one private node via `--peer tcp://host:11010`"
            );
        }
        (Vec::new(), args.extra_peers.clone())
    } else {
        if !args.json {
            println!(
                "{} Probing public EasyTier rendezvous nodes (bypassing Fake-IP)...",
                "==>".cyan().bold()
            );
        }
        let selection = peers::discover_and_select_peers(&network_name, &args.extra_peers).await?;
        (selection.combined, args.extra_peers.clone())
    };

    let net_cfg = NetworkConfig {
        network_name: network_name.clone(),
        network_secret: network_secret.clone(),
        subnet: subnet.clone(),
        dhcp: false,
        fixed_ip: Some(seed_ip.clone()),
        peers: public_peers,
        display_name: args.name.clone(),
        created_at: Utc::now(),
        latency_first: true,
        enable_kcp_proxy: true,
        no_tun: args.no_tun,
        custom_peers,
        private_only: args.private_only,
        custom_forwards: Vec::new(),
    };
    let effective_peers = net_cfg.effective_peers();
    cfg.network = Some(net_cfg);
    cfg.upsert_active_profile();
    cfg.validate_isolation()?;
    cfg.save()?;

    if !args.json {
        println!(
            "{} Starting isolated EasyTier instance (rpc={}, mode={:?}{})...",
            "==>".cyan().bold(),
            cfg.rpc_portal(),
            cfg.runtime_mode,
            if args.no_tun { ", --no-tun" } else { "" }
        );
    }
    let pid = easytier::start_mesh_daemon(&cfg, args.no_tun).await?;

    // Check RustDesk direct-server locally (never modifies passwords)
    let rd_note = check_or_enable_local_rustdesk(false).await;

    let ssh_pubkey = if args.no_ssh_key {
        None
    } else {
        ssh::read_local_public_key()
            .ok()
            .flatten()
            .map(|k| k.raw_line)
    };

    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Mesh,
        network_name: network_name.clone(),
        network_secret,
        subnet: subnet.clone(),
        peers: effective_peers.clone(),
        display_name: args.name,
        ssh_pubkey,
        assist_target_ip: None,
        assist_target_port: None,
        issued_at: Some(Utc::now().timestamp()),
        expires_at: None,
    };

    let pin = args.pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref())?;
    let join_cmd = pack::render_join_command(&token_str, pin.is_some(), false);

    if args.json {
        let out = serde_json::json!({
            "network_name": network_name,
            "subnet": subnet,
            "seed_ip": seed_ip,
            "rpc_portal": cfg.rpc_portal(),
            "pid": pid,
            "peers": effective_peers,
            "private_only": args.private_only,
            "token": token_str,
            "pin": pin,
            "join_command": join_cmd,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }

    println!("\n{}", "TetherDesk Mesh Initialized!".green().bold());
    println!("  Network:     {}", network_name.bold());
    println!(
        "  Subnet:      {} (this node: {})",
        subnet.cyan(),
        seed_ip.green()
    );
    println!(
        "  Isolation:   {:?} | RPC {} | PID {}",
        cfg.runtime_mode,
        cfg.rpc_portal(),
        pid
    );
    println!("  Peers:       {}", effective_peers.join(", "));
    if let Some(note) = rd_note {
        println!("  RustDesk:    {note}");
    }
    if let Some(p) = &pin {
        println!("  Token PIN:   {} (share separately)", p.yellow().bold());
    }
    println!("\n{}", "Pairing Token:".bold());
    println!("  {}", token_str.cyan());
    println!("\n{}", "One-line Join Command:".bold());
    println!("  {join_cmd}");
    if args.qr {
        if let Ok(qr) = token::render_qr_unicode(&token_str) {
            println!("\n{}\n{qr}", "Pairing QR Code:".bold());
        }
    }

    if !args.no_service {
        println!(
            "\n{} Running in isolated user mode (PID {pid}). To install as an OS service later, generate the isolated service manifest via `tether pack` or run with system privileges.",
            "Tip:".yellow().bold()
        );
    }

    Ok(())
}

async fn cmd_join(args: JoinArgs) -> Result<()> {
    let mut cfg = TetherConfig::load_or_default()?;
    cfg.validate_isolation()?;

    let pin = if token::is_pin_protected(&args.token)? {
        match args.pin {
            Some(p) => Some(p),
            None => {
                let entered = Password::new()
                    .with_prompt("Enter 6-digit TetherDesk PIN")
                    .interact()?;
                Some(entered)
            }
        }
    } else {
        None
    };

    let payload = token::decode_token(&args.token, pin.as_deref())?;
    if payload.mode != TokenMode::Mesh {
        bail!("This token is an Assist session token. Use `tether assist join <token>` instead.");
    }

    println!(
        "{} Joining encrypted mesh `{}` (subnet {})...",
        "==>".cyan().bold(),
        payload.network_name.bold(),
        payload.subnet.cyan()
    );

    // Ensure official EasyTier binaries are available (direct from GitHub Releases if missing)
    let bins = easytier::ensure_binaries(&cfg).await?;
    println!(
        "  EasyTier:    {} ({})",
        bins.core.display(),
        bins.version.as_deref().unwrap_or("unknown")
    );

    let user_supplied_ip = args.ip.is_some();
    let mut assigned_ip = match args.ip {
        Some(ip) => ip,
        None => {
            let device_id = cfg.stable_device_id();
            tether_core::config::deterministic_member_ip_with_seed(
                &payload.subnet,
                &cfg.hostname,
                &device_id,
                &[],
            )?
            .to_string()
        }
    };
    cfg.network = Some(NetworkConfig {
        network_name: payload.network_name.clone(),
        network_secret: payload.network_secret.clone(),
        subnet: payload.subnet.clone(),
        dhcp: false,
        fixed_ip: Some(assigned_ip.clone()),
        peers: payload.peers.clone(),
        display_name: payload.display_name.clone(),
        created_at: Utc::now(),
        latency_first: true,
        enable_kcp_proxy: true,
        no_tun: args.no_tun,
        custom_peers: Vec::new(),
        private_only: false,
        custom_forwards: Vec::new(),
    });
    cfg.upsert_active_profile();
    cfg.validate_isolation()?;
    cfg.save()?;

    let mut pid = easytier::start_mesh_daemon(&cfg, args.no_tun).await?;
    if !user_supplied_ip {
        if let Ok(Some(reassigned)) = easytier::reconcile_ip_collision(&mut cfg, args.no_tun).await
        {
            assigned_ip = reassigned;
            if let Some(new_pid) = easytier::read_managed_pid(&cfg) {
                pid = new_pid;
            }
            println!(
                "  {} Detected virtual IP collision; automatically reassigned to {}",
                "Info:".yellow().bold(),
                assigned_ip.green()
            );
        }
    }
    println!(
        "  Daemon:      Started isolated EasyTier (PID {}, RPC {}, IP: {})",
        pid,
        cfg.rpc_portal(),
        assigned_ip
    );

    // RustDesk automation boundary: ONLY enable direct-server='Y', NEVER modify passwords
    let rd_note = check_or_enable_local_rustdesk(args.yes).await;
    if let Some(note) = rd_note {
        println!("  RustDesk:    {note}");
    }

    // SSH public key import: ALWAYS show SHA256 fingerprint and require explicit confirmation
    if let Some(pk_line) = &payload.ssh_pubkey {
        if let Ok(info) = ssh::parse_public_key(pk_line) {
            println!("\n{}", "Initiator SSH Public Key Included:".yellow().bold());
            println!("  Type:        {}", info.key_type);
            println!("  Fingerprint: {}", info.fingerprint_sha256.cyan());
            if let Some(c) = &info.comment {
                println!("  Comment:     {c}");
            }
            let allow = if args.accept_ssh_key {
                true
            } else if atty_interactive() {
                Confirm::new()
                    .with_prompt("Authorize this SSH public key in ~/.ssh/authorized_keys?")
                    .default(false)
                    .interact()?
            } else {
                false
            };

            if allow {
                let ak = ssh::default_authorized_keys_path()?;
                let added = ssh::install_authorized_key(&ak, &info)?;
                if added {
                    println!("  {} Added public key to {}", "✓".green(), ak.display());
                } else {
                    println!(
                        "  {} Public key already present in {}",
                        "✓".green(),
                        ak.display()
                    );
                }
            } else {
                println!("  Skipped SSH public key import.");
            }
        }
    }

    println!(
        "\n{} Joined `{}` successfully. Run `tether list` to view peers and sync ~/.ssh/config.",
        "✓".green().bold(),
        payload.network_name
    );

    if !args.no_service {
        let plat = current_platform();
        let manifest = plat.render_service_manifest(
            &cfg.service_name,
            &bins.core.to_string_lossy(),
            &cfg.easytier_config_path().to_string_lossy(),
            &cfg.rpc_portal(),
            &cfg.log_dir().to_string_lossy(),
        );
        let svc_path = cfg.data_dir.join(format!("{}.unit", cfg.service_name));
        let _ = std::fs::write(&svc_path, manifest);
        println!(
            "  {} Isolated service unit template saved to {}",
            "Info:".cyan(),
            svc_path.display()
        );
    }

    Ok(())
}

async fn cmd_pack(args: PackArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let net = cfg
        .network
        .as_ref()
        .context("No active TetherDesk network configured. Run `tether init` first.")?;

    let ssh_pubkey = ssh::read_local_public_key()
        .ok()
        .flatten()
        .map(|k| k.raw_line);

    let now_ts = Utc::now().timestamp();
    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Mesh,
        network_name: net.network_name.clone(),
        network_secret: net.network_secret.clone(),
        subnet: net.subnet.clone(),
        peers: net.effective_peers(),
        display_name: net.display_name.clone(),
        ssh_pubkey,
        assist_target_ip: None,
        assist_target_port: None,
        issued_at: Some(now_ts),
        expires_at: args.ttl.filter(|&t| t > 0).map(|t| now_ts + t as i64),
    };

    let pin = args.pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref())?;

    let fmt = match args.format {
        CliPackFormat::Cmd => PackFormat::Cmd,
        CliPackFormat::Script => PackFormat::Script,
    };

    let target_os = match args.os {
        Some(CliScriptOs::Macos) => ScriptOs::MacOs,
        Some(CliScriptOs::Linux) => ScriptOs::Linux,
        Some(CliScriptOs::Windows) => ScriptOs::Windows,
        None => match current_platform().os_kind() {
            OsKind::MacOs => ScriptOs::MacOs,
            OsKind::Windows => ScriptOs::Windows,
            OsKind::Linux => ScriptOs::Linux,
        },
    };

    let content = match fmt {
        PackFormat::Cmd => pack::render_join_command(&token_str, pin.is_some(), false),
        PackFormat::Script => {
            pack::render_mesh_bootstrap_script(&payload, &token_str, pin.is_some(), target_os)
        }
    };

    if let Some(p) = pin {
        eprintln!(
            "Token PIN: {} (share via a separate channel)",
            p.yellow().bold()
        );
    }

    if let Some(out_path) = args.output {
        if fmt == PackFormat::Script {
            pack::write_executable_script(&out_path, &content)?;
        } else {
            std::fs::write(&out_path, &content)?;
        }
        println!("{} Exported to {}", "✓".green().bold(), out_path.display());
    } else {
        println!("{content}");
    }

    if args.qr {
        if let Ok(qr) = token::render_qr_unicode(&token_str) {
            println!("\n{}\n{qr}", "Pairing QR Code:".bold());
        }
    }

    Ok(())
}

async fn cmd_assist(args: AssistArgs) -> Result<()> {
    match args.action {
        None => {
            cmd_assist_host(AssistHostArgs {
                port: DEFAULT_ASSIST_LOCAL_FORWARD_PORT,
                pin: false,
                output: None,
                os: None,
                extra_peers: Vec::new(),
                ttl: DEFAULT_ASSIST_TTL_SECS,
                timeout: None,
                json: false,
            })
            .await
        }
        Some(AssistAction::Host(h)) => cmd_assist_host(h).await,
        Some(AssistAction::Join(j)) => cmd_assist_join(j).await,
    }
}

async fn cmd_assist_host(args: AssistHostArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let (network_name, network_secret) = generate_network_credentials(Some("assist"));
    let selection = peers::discover_and_select_peers(&network_name, &args.extra_peers).await?;

    let local_port = easytier::pick_free_local_port(args.port);
    let rpc_port = easytier::pick_free_local_port(DEFAULT_ASSIST_RPC_PORT);

    let now_ts = Utc::now().timestamp();
    let expires_at = (args.ttl > 0).then(|| now_ts + args.ttl as i64);
    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Assist,
        network_name: network_name.clone(),
        network_secret: network_secret.clone(),
        subnet: DEFAULT_ASSIST_SUBNET.to_string(),
        peers: selection.combined.clone(),
        display_name: Some("Remote Assist".into()),
        ssh_pubkey: None,
        assist_target_ip: Some(ASSIST_TARGET_IP.to_string()),
        assist_target_port: Some(RUSTDESK_DIRECT_PORT),
        issued_at: Some(now_ts),
        expires_at,
    };

    let pin = args.pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref())?;
    let join_cmd = pack::render_join_command(&token_str, pin.is_some(), true);

    if let Some(out_path) = &args.output {
        let target_os = match args.os {
            Some(CliScriptOs::Macos) => ScriptOs::MacOs,
            Some(CliScriptOs::Linux) => ScriptOs::Linux,
            Some(CliScriptOs::Windows) => ScriptOs::Windows,
            None => match current_platform().os_kind() {
                OsKind::MacOs => ScriptOs::MacOs,
                OsKind::Windows => ScriptOs::Windows,
                OsKind::Linux => ScriptOs::Linux,
            },
        };
        let script = pack::render_assist_target_script(&payload, target_os);
        pack::write_executable_script(out_path, &script)?;
    }

    let spec = AssistTunnelSpec {
        network_name: network_name.clone(),
        network_secret,
        peers: selection.combined.clone(),
        is_helper: true,
        local_forward_port: local_port,
        target_rustdesk_port: RUSTDESK_DIRECT_PORT,
        rpc_port,
    };

    let mut guard = AssistSessionGuard::spawn(&cfg, &spec).await?;
    let local_addr = guard
        .local_bind
        .clone()
        .unwrap_or_else(|| format!("127.0.0.1:{local_port}"));

    if args.json {
        let out = serde_json::json!({
            "mode": "assist-host",
            "network_name": network_name,
            "local_forward": local_addr,
            "rpc_portal": guard.rpc_portal,
            "peers": selection.combined,
            "token": token_str,
            "pin": pin,
            "join_command": join_cmd,
        });
        println!("{}", serde_json::to_string(&out)?);
    } else {
        println!(
            "\n{}",
            "TetherDesk Ephemeral Remote Assist Active (--no-tun, zero sudo)"
                .green()
                .bold()
        );
        println!(
            "  Local Forward: {} -> remote RustDesk :21118",
            local_addr.cyan().bold()
        );
        println!("  Rendezvous:    {}", selection.combined.join(", "));
        if let Some(p) = &pin {
            println!("  PIN:           {}", p.yellow().bold());
        }
        if let Some(out_path) = &args.output {
            println!("  Target Script: {}", out_path.display());
        }
        println!("\n{}", "Ask the target machine to run:".bold());
        println!("  {join_cmd}");
        println!(
            "\n{} Once connected, open RustDesk to `{}` or run `tether open {}`.",
            "Connect:".cyan().bold(),
            local_addr,
            local_addr
        );
        println!("Press Ctrl+C to end the session and automatically tear down the tunnel.");
    }

    let effective_timeout = args.timeout.or_else(|| (args.ttl > 0).then_some(args.ttl));
    wait_until_ctrl_c_or_timeout(effective_timeout).await;
    guard.stop();
    if !args.json {
        println!(
            "\n{} Ephemeral assist tunnel closed cleanly with zero leftover state.",
            "✓".green().bold()
        );
    }
    Ok(())
}

async fn cmd_assist_join(args: AssistJoinArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;

    let pin = if token::is_pin_protected(&args.token)? {
        match args.pin {
            Some(p) => Some(p),
            None => Some(
                Password::new()
                    .with_prompt("Enter 6-digit Assist PIN")
                    .interact()?,
            ),
        }
    } else {
        None
    };

    let payload = token::decode_token(&args.token, pin.as_deref())?;
    if payload.mode != TokenMode::Assist {
        bail!("This token is a permanent Mesh token. Use `tether join <token>` instead.");
    }

    // Track whether we temporarily flip RustDesk direct-server so we can restore on exit
    let platform = current_platform();
    let rd_backup: Option<(PathBuf, Vec<u8>)> = if let Some(dir) = platform.rustdesk_config_dir() {
        let cfg2 = dir.join("RustDesk2.toml");
        let original = std::fs::read(&cfg2).ok();
        let res = rustdesk::enable_direct_server(&dir)?;
        if res.changed {
            println!(
                "{} Temporarily enabled RustDesk direct IP (will auto-restore on exit).",
                "==>".cyan()
            );
            original.map(|bytes| (cfg2, bytes))
        } else {
            None
        }
    } else {
        None
    };

    let rpc_port = easytier::pick_free_local_port(DEFAULT_ASSIST_RPC_PORT + 10);
    let spec = AssistTunnelSpec {
        network_name: payload.network_name.clone(),
        network_secret: payload.network_secret.clone(),
        peers: payload.peers.clone(),
        is_helper: false,
        local_forward_port: 0,
        target_rustdesk_port: payload.assist_target_port.unwrap_or(RUSTDESK_DIRECT_PORT),
        rpc_port,
    };

    let mut guard = AssistSessionGuard::spawn(&cfg, &spec).await?;
    println!(
        "{} Connected to ephemeral assist tunnel (`--no-tun`, zero sudo, zero proxy conflict).",
        "✓".green().bold()
    );
    println!("Press Ctrl+C to end assistance immediately and restore clean state.");

    let effective_timeout = args.timeout.or_else(|| {
        payload
            .remaining_ttl_secs()
            .and_then(|s| u64::try_from(s.max(1)).ok())
    });
    wait_until_ctrl_c_or_timeout(effective_timeout).await;
    guard.stop();

    if let Some((path, bytes)) = rd_backup {
        let _ = std::fs::write(&path, bytes);
        println!("{} Restored original RustDesk2.toml.", "✓".green());
    }
    println!(
        "{} Assist tunnel terminated cleanly. No background processes remain.",
        "✓".green().bold()
    );
    Ok(())
}

async fn wait_until_ctrl_c_or_timeout(timeout_secs: Option<u64>) {
    match timeout_secs {
        Some(secs) => {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = tokio::time::sleep(Duration::from_secs(secs)) => {}
            }
        }
        None => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}

async fn cmd_list(args: ListArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let node_status = easytier::query_node_status_async(&cfg).await;
    let rows =
        easytier::inspect_mesh_devices(&cfg, &node_status, Duration::from_millis(1200)).await?;

    // Automatically & losslessly sync `~/.ssh/config` managed block for remote online mesh peers
    let mut ssh_synced = false;
    if !args.no_sync_ssh {
        let entries: Vec<SshHostEntry> = rows
            .iter()
            .filter(|r| !r.is_local && !r.ipv4.is_empty())
            .map(|r| SshHostEntry {
                alias: r.ssh_alias.clone(),
                hostname_ip: r.ssh_host.clone(),
                user: cfg
                    .device_pref(&r.hostname)
                    .and_then(|p| p.ssh_user.clone()),
                port: r.ssh_port,
            })
            .collect();
        if let Ok(ssh_cfg_path) = ssh::default_ssh_config_path() {
            ssh_synced = ssh::sync_ssh_config(&ssh_cfg_path, &entries).unwrap_or(false);
        }
    }

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "rpc_portal": cfg.rpc_portal(),
                "ssh_config_updated": ssh_synced,
                "devices": rows,
            }))?
        );
        return Ok(());
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL_CONDENSED).set_header(vec![
        Cell::new("Hostname").add_attribute(Attribute::Bold),
        Cell::new("Virtual IP").add_attribute(Attribute::Bold),
        Cell::new("Link").add_attribute(Attribute::Bold),
        Cell::new("RTT (ms)").add_attribute(Attribute::Bold),
        Cell::new("Loss").add_attribute(Attribute::Bold),
        Cell::new("RustDesk :21118").add_attribute(Attribute::Bold),
        Cell::new("SSH :22").add_attribute(Attribute::Bold),
        Cell::new("SSH Alias").add_attribute(Attribute::Bold),
    ]);

    for r in &rows {
        let link_cell = if r.is_local {
            Cell::new("Local").fg(Color::Cyan)
        } else if r.link.starts_with("P2P") {
            Cell::new(format!("🟢 {}", r.link)).fg(Color::Green)
        } else {
            Cell::new(format!("🟡 {}", r.link)).fg(Color::Yellow)
        };
        let rd_cell = if r.rustdesk_21118 {
            Cell::new("✓ Open").fg(Color::Green)
        } else {
            Cell::new("✗ Closed").fg(Color::Red)
        };
        let ssh_cell = if r.ssh_22 {
            Cell::new("✓ Open").fg(Color::Green)
        } else {
            Cell::new("–").fg(Color::DarkGrey)
        };

        table.add_row(vec![
            Cell::new(&r.hostname),
            Cell::new(&r.ipv4),
            link_cell,
            Cell::new(&r.rtt_ms),
            Cell::new(&r.loss_rate),
            rd_cell,
            ssh_cell,
            Cell::new(if r.is_local { "-" } else { &r.ssh_alias }),
        ]);
    }

    println!("{table}");
    if !args.no_sync_ssh {
        let status_msg = if ssh_synced {
            "Updated `~/.ssh/config` managed block (ready for Antigravity / VS Code / Cursor Remote SSH)."
        } else {
            "`~/.ssh/config` managed block is up to date."
        };
        println!("{} {status_msg}", "SSH Sync:".cyan().bold());
    }
    Ok(())
}

async fn cmd_open(args: OpenArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let node_status = easytier::query_node_status_async(&cfg).await;

    // Allow direct `127.0.0.1:<port>` (Assist mode) without requiring active mesh lookup
    let (resolved_ip, matched_hostname, direct_override) = if args.host.starts_with("127.0.0.1:")
        || args.host.contains(':')
    {
        (args.host.clone(), None, true)
    } else if args.host.parse::<Ipv4Addr>().is_ok() {
        (args.host.clone(), None, false)
    } else {
        let peers_list = easytier::query_peers_async(&cfg).await?;
        let query = args.host.to_lowercase();
        let matched = peers_list.into_iter().find(|p| {
            !p.is_public_server
                && (p.hostname.to_lowercase() == query
                    || ssh::alias_for_host(&p.hostname) == query
                    || p.ipv4 == args.host)
        });
        match matched {
                Some(p) if !p.ipv4.is_empty() => (p.ipv4, Some(p.hostname), false),
                _ => bail!(
                    "Device `{}` not found in active TetherDesk mesh. Run `tether list` to see online devices.",
                    args.host
                ),
            }
    };

    if let Some(ide_raw) = &args.ide {
        let kind = IdeKind::parse_str(ide_raw).ok_or_else(|| {
            anyhow::anyhow!(
                "Unsupported IDE `{ide_raw}`. Supported values: vscode, cursor, antigravity"
            )
        })?;
        // Ensure ~/.ssh/config is synced so Remote-SSH resolves alias + loopback port + saved User
        let devices =
            easytier::inspect_mesh_devices(&cfg, &node_status, Duration::from_millis(650))
                .await
                .unwrap_or_default();
        if !devices.is_empty() {
            let entries: Vec<SshHostEntry> = devices
                .iter()
                .filter(|d| !d.is_local && !d.ipv4.is_empty())
                .map(|d| SshHostEntry {
                    alias: d.ssh_alias.clone(),
                    hostname_ip: d.ssh_host.clone(),
                    user: cfg
                        .device_pref(&d.hostname)
                        .and_then(|p| p.ssh_user.clone()),
                    port: d.ssh_port,
                })
                .collect();
            if let Ok(path) = ssh::default_ssh_config_path() {
                let _ = ssh::sync_ssh_config(&path, &entries);
            }
        }
        let base_alias = matched_hostname
            .as_deref()
            .map(ssh::alias_for_host)
            .unwrap_or_else(|| args.host.clone());
        let target_alias = match &args.user {
            Some(u) => format!("{u}@{base_alias}"),
            None => base_alias,
        };
        let remote_dir = args.dir.clone().or_else(|| {
            matched_hostname
                .as_deref()
                .and_then(|h| cfg.device_pref(h))
                .and_then(|p| p.remote_dir.clone())
        });
        let msg = ide::launch_ide_remote_ssh(kind, &target_alias, remote_dir.as_deref())?;
        println!("{} {msg}", "==>".cyan().bold());
        return Ok(());
    }

    if args.ssh {
        let (ssh_host, ssh_port) = if !direct_override && node_status.running && node_status.no_tun
        {
            let (bind, port) = easytier::ensure_port_forward(&cfg, &resolved_ip, 22)?;
            println!(
                "{} Zero-TUN loopback forward active: {} -> {}:22",
                "==>".cyan().bold(),
                bind.green(),
                resolved_ip
            );
            ("127.0.0.1".to_string(), Some(port))
        } else {
            (resolved_ip.clone(), None)
        };
        let effective_user = args.user.clone().or_else(|| {
            matched_hostname
                .as_deref()
                .and_then(|h| cfg.device_pref(h))
                .and_then(|p| p.ssh_user.clone())
        });
        let dest = match &effective_user {
            Some(u) => format!("{u}@{ssh_host}"),
            None => ssh_host,
        };
        println!("{} Connecting via SSH to {}...", "==>".cyan().bold(), dest);
        let mut cmd = StdCommand::new("ssh");
        if let Some(p) = ssh_port {
            cmd.args(["-p", &p.to_string()]);
        }
        let status = cmd.arg(&dest).status()?;
        if !status.success() {
            bail!("ssh exited with {status}");
        }
    } else {
        let rd_target = if !direct_override && node_status.running && node_status.no_tun {
            let (bind, _) =
                easytier::ensure_port_forward(&cfg, &resolved_ip, RUSTDESK_DIRECT_PORT)?;
            println!(
                "{} Zero-TUN loopback forward active: {} -> {}:21118",
                "==>".cyan().bold(),
                bind.green(),
                resolved_ip
            );
            bind
        } else {
            resolved_ip
        };
        println!(
            "{} Launching RustDesk direct connection to {}...",
            "==>".cyan().bold(),
            rd_target.green()
        );
        current_platform().launch_rustdesk_connect(&rd_target)?;
    }
    Ok(())
}

async fn cmd_doctor(args: DoctorArgs) -> Result<()> {
    let mut cfg = TetherConfig::load_or_default()?;
    let report = doctor::run_doctor(&cfg).await;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!(
        "\n{}",
        "TetherDesk Full-Chain Diagnostics (read-only)"
            .bold()
            .underline()
    );
    for c in &report.checks {
        let badge = match c.severity {
            CheckSeverity::Pass => "🟢 PASS".green().bold().to_string(),
            CheckSeverity::Warn => "🟡 WARN".yellow().bold().to_string(),
            CheckSeverity::Fail => "🔴 FAIL".red().bold().to_string(),
        };
        println!("\n[{badge}] {} — {}", c.category.cyan(), c.title.bold());
        println!("       {}", c.summary);
        if let Some(detail) = &c.detail {
            println!("       {}", detail.dimmed());
        }
    }

    if let Some(yaml) = &report.proxy_yaml_snippet {
        println!(
            "\n{}",
            "Recommended FlClash / Clash / Mihomo Override YAML (copy manually; never auto-modified):"
                .yellow()
                .bold()
        );
        println!("{yaml}");
    }

    if args.fix {
        if report.fix_actions.is_empty() {
            println!(
                "\n{} No automated remediation actions needed.",
                "✓".green().bold()
            );
            return Ok(());
        }

        println!(
            "\n{}",
            "Interactive Remediation Plan (--fix):".cyan().bold()
        );
        for action in &report.fix_actions {
            match action {
                FixAction::EnableRustDeskDirectServer { description } => {
                    if Confirm::new()
                        .with_prompt(format!("Apply fix: {description}?"))
                        .default(true)
                        .interact()?
                    {
                        if let Some(dir) = current_platform().rustdesk_config_dir() {
                            let res = rustdesk::enable_direct_server(&dir)?;
                            println!("  {} Updated {}", "✓".green(), res.config_path.display());
                        }
                    }
                }
                FixAction::RefreshBootstrapPeers { description } => {
                    if Confirm::new()
                        .with_prompt(format!("Apply fix: {description}?"))
                        .default(true)
                        .interact()?
                    {
                        if let Some(net) = &mut cfg.network {
                            let sel =
                                peers::discover_and_select_peers(&net.network_name, &[]).await?;
                            net.peers = sel.combined.clone();
                            cfg.save()?;
                            let reloaded = easytier::reload_mesh_daemon_if_running(&cfg)
                                .await
                                .ok()
                                .flatten();
                            println!(
                                "  {} Updated peers to: {}{}",
                                "✓".green(),
                                sel.combined.join(", "),
                                if let Some(pid) = reloaded {
                                    format!(" (reloaded daemon PID {pid})")
                                } else {
                                    String::new()
                                }
                            );
                        }
                    }
                }
                FixAction::SyncSshConfig { description } => {
                    if Confirm::new()
                        .with_prompt(format!("Apply fix: {description}?"))
                        .default(true)
                        .interact()?
                    {
                        let peers_list = easytier::query_peers(&cfg)?;
                        let entries: Vec<SshHostEntry> = peers_list
                            .into_iter()
                            .filter(|p| !p.is_local && !p.is_public_server && !p.ipv4.is_empty())
                            .map(|p| SshHostEntry {
                                alias: ssh::alias_for_host(&p.hostname),
                                hostname_ip: p.ipv4,
                                user: None,
                                port: None,
                            })
                            .collect();
                        let path = ssh::default_ssh_config_path()?;
                        ssh::sync_ssh_config(&path, &entries)?;
                        println!("  {} Synced {}", "✓".green(), path.display());
                    }
                }
            }
        }
    }

    Ok(())
}

async fn cmd_peers(args: PeersArgs) -> Result<()> {
    match args.action {
        PeersAction::Refresh {
            apply,
            extra_peers,
            json,
        } => {
            let mut cfg = TetherConfig::load_or_default()?;
            let net_name = cfg
                .network
                .as_ref()
                .map(|n| n.network_name.clone())
                .unwrap_or_else(|| "tether-default-preview".to_string());

            let selection = peers::discover_and_select_peers(&net_name, &extra_peers).await?;

            let mut reloaded_pid = None;
            if apply {
                let net = cfg.network.as_mut().context(
                    "No active network in config; run `tether init` or `tether join` first",
                )?;
                net.peers = selection.combined.clone();
                cfg.save()?;
                reloaded_pid = easytier::reload_mesh_daemon_if_running(&cfg)
                    .await
                    .ok()
                    .flatten();
            }

            if json {
                println!("{}", serde_json::to_string_pretty(&selection)?);
                return Ok(());
            }

            let mut table = Table::new();
            table.load_preset(UTF8_FULL_CONDENSED).set_header(vec![
                "Peer URI",
                "Real IP",
                "Status",
                "RTT (ms)",
                "Fake-IP Bypassed",
                "Note",
            ]);
            for p in &selection.probed {
                table.add_row(vec![
                    Cell::new(&p.uri),
                    Cell::new(p.resolved_ip.as_deref().unwrap_or("-")),
                    if p.reachable {
                        Cell::new("🟢 Alive").fg(Color::Green)
                    } else {
                        Cell::new("🔴 Dead").fg(Color::Red)
                    },
                    Cell::new(
                        p.rtt_ms
                            .map(|r| format!("{r:.1}"))
                            .unwrap_or_else(|| "-".into()),
                    ),
                    Cell::new(if p.fake_ip_bypassed { "Yes" } else { "No" }),
                    Cell::new(&p.reason),
                ]);
            }
            println!("{table}");
            println!(
                "\n{} Deterministic Primary ({net_name}): {}",
                "Rendezvous:".cyan().bold(),
                selection.primary.join(", ").green()
            );
            if !selection.backups.is_empty() {
                println!(
                    "{} Local Low-RTT Backup: {}",
                    "Backup:    ".cyan().bold(),
                    selection.backups.join(", ")
                );
            }
            if apply {
                let note = match reloaded_pid {
                    Some(pid) => format!("and reloaded EasyTier daemon (PID {pid})"),
                    None => "(daemon not running; takes effect on next start)".to_string(),
                };
                println!(
                    "{} Applied refreshed peer list to config {note}.",
                    "✓".green().bold()
                );
            }
            Ok(())
        }
    }
}

fn cmd_stop() -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let stopped = easytier::stop_mesh_daemon(&cfg)?;
    if stopped {
        println!(
            "{} Stopped isolated TetherDesk EasyTier daemon (system production EasyTier untouched).",
            "✓".green().bold()
        );
    } else {
        println!("No managed TetherDesk daemon was running.");
    }
    Ok(())
}

async fn cmd_forward(args: ForwardArgs) -> Result<()> {
    let mut cfg = TetherConfig::load_or_default()?;
    match args.action {
        ForwardAction::List => {
            let live = easytier::list_port_forwards_async(&cfg)
                .await
                .unwrap_or_default();
            let saved = cfg
                .network
                .as_ref()
                .map(|n| n.custom_forwards.clone())
                .unwrap_or_default();
            if live.is_empty() && saved.is_empty() {
                println!("No active or saved port forwards.");
                return Ok(());
            }
            let mut table = Table::new();
            table.load_preset(UTF8_FULL_CONDENSED).set_header(vec![
                "Proto",
                "Local Bind",
                "Remote Target",
                "Label",
            ]);
            for f in &live {
                let label = saved
                    .iter()
                    .find(|s| format!("{}:{}", s.remote_ip, s.remote_port) == f.dst_addr)
                    .map(|s| s.label.as_str())
                    .unwrap_or("-");
                table.add_row(vec![
                    Cell::new(&f.proto),
                    Cell::new(&f.bind_addr).fg(Color::Green),
                    Cell::new(&f.dst_addr),
                    Cell::new(label),
                ]);
            }
            println!("{table}");
            Ok(())
        }
        ForwardAction::Add {
            host,
            remote_port,
            local,
            label,
        } => {
            let (remote_ip, remote_host) = if host.parse::<Ipv4Addr>().is_ok() {
                (host.clone(), host.clone())
            } else {
                let peers_list = easytier::query_peers_async(&cfg).await?;
                let q = host.to_lowercase();
                let found = peers_list.into_iter().find(|p| {
                    !p.is_public_server
                        && (p.hostname.to_lowercase() == q
                            || ssh::alias_for_host(&p.hostname) == q
                            || p.ipv4 == host)
                });
                match found {
                    Some(p) if !p.ipv4.is_empty() => (p.ipv4, p.hostname),
                    _ => bail!("Device `{host}` not found in active mesh."),
                }
            };
            let (bind, local_port) =
                easytier::add_custom_port_forward(&cfg, &remote_ip, remote_port, local)?;
            let rule_label = label.unwrap_or_else(|| format!("{remote_host}:{remote_port}"));
            if let Some(net) = cfg.network.as_mut() {
                net.custom_forwards.retain(|r| {
                    !(r.remote_ip == remote_ip && r.remote_port == remote_port)
                        && r.local_port != local_port
                });
                net.custom_forwards.push(SavedForwardRule {
                    label: rule_label.clone(),
                    remote_host: remote_host.clone(),
                    remote_ip: remote_ip.clone(),
                    remote_port,
                    local_port,
                });
                cfg.upsert_active_profile();
                cfg.save()?;
            }
            println!(
                "{} Dev Tunnel active: {} -> {}:{} ({})",
                "✓".green().bold(),
                bind.cyan().bold(),
                remote_ip,
                remote_port,
                rule_label
            );
            Ok(())
        }
        ForwardAction::Remove { bind } => {
            let bind_addr = if bind.contains(':') {
                bind.clone()
            } else {
                format!("127.0.0.1:{bind}")
            };
            let _ = easytier::remove_port_forward(&cfg, "tcp", &bind_addr, None);
            if let Some(port) = bind_addr
                .rsplit(':')
                .next()
                .and_then(|s| s.parse::<u16>().ok())
            {
                if let Some(net) = cfg.network.as_mut() {
                    net.custom_forwards.retain(|r| r.local_port != port);
                    cfg.upsert_active_profile();
                    cfg.save()?;
                }
            }
            println!("{} Removed port forward {}", "✓".green().bold(), bind_addr);
            Ok(())
        }
    }
}

async fn cmd_profile(args: ProfileArgs) -> Result<()> {
    let mut cfg = TetherConfig::load_or_default()?;
    match args.action {
        ProfileAction::List => {
            let active_name = cfg.network.as_ref().map(|n| n.network_name.clone());
            let profiles = cfg.all_profiles();
            if profiles.is_empty() {
                println!("No saved network profiles yet. Run `tether init` or `tether join`.");
                return Ok(());
            }
            let mut table = Table::new();
            table.load_preset(UTF8_FULL_CONDENSED).set_header(vec![
                "Active",
                "Network Name",
                "Label",
                "Subnet",
                "Mode",
                "Peers",
            ]);
            for p in profiles {
                let is_active = active_name.as_deref() == Some(p.network_name.as_str());
                let mode = if p.private_only {
                    "Private-Only"
                } else if p.no_tun {
                    "No-TUN"
                } else {
                    "TUN"
                };
                table.add_row(vec![
                    if is_active {
                        Cell::new("● Active").fg(Color::Green)
                    } else {
                        Cell::new(" ")
                    },
                    Cell::new(&p.network_name),
                    Cell::new(p.display_name.as_deref().unwrap_or("-")),
                    Cell::new(&p.subnet),
                    Cell::new(mode),
                    Cell::new(p.effective_peers().len().to_string()),
                ]);
            }
            println!("{table}");
            Ok(())
        }
        ProfileAction::Use { name } => {
            let target = cfg.switch_profile(&name)?;
            cfg.save()?;
            let pid = easytier::start_mesh_daemon(&cfg, target.no_tun).await?;
            let _ = easytier::restore_saved_forwards(&cfg).await;
            println!(
                "{} Switched to profile `{}` (subnet {}, PID {})",
                "✓".green().bold(),
                target.network_name,
                target.subnet,
                pid
            );
            Ok(())
        }
        ProfileAction::Delete { name } => {
            if cfg.delete_profile(&name) {
                cfg.save()?;
                println!("{} Deleted profile `{name}`.", "✓".green().bold());
            } else {
                bail!("Saved profile `{name}` not found.");
            }
            Ok(())
        }
    }
}

fn cmd_logs(args: LogsArgs) -> Result<()> {
    let cfg = TetherConfig::load_or_default()?;
    let tail = easytier::read_kernel_log_tail(&cfg, args.lines);
    if tail.is_empty() {
        println!(
            "No kernel logs found yet at {}",
            cfg.log_dir().join("easytier.log").display()
        );
    } else {
        println!("{tail}");
    }
    Ok(())
}

async fn check_or_enable_local_rustdesk(auto_yes: bool) -> Option<String> {
    let rd = rustdesk::inspect_local().await;
    if !rd.installed {
        return Some("RustDesk not detected locally (optional for SSH-only nodes)".into());
    }
    if rd.direct_server_enabled {
        let mut msg = format!(
            "direct-server=Y already enabled (21118 listening={})",
            rd.port_21118_listening
        );
        if !rd.has_permanent_password_configured {
            msg.push_str(
                " — tip: set a permanent password inside RustDesk UI for unattended login",
            );
        }
        return Some(msg);
    }

    let proceed = if auto_yes {
        true
    } else if atty_interactive() {
        Confirm::new()
            .with_prompt("Enable RustDesk `direct-server = 'Y'` (does NOT touch your password)?")
            .default(true)
            .interact()
            .unwrap_or(false)
    } else {
        true
    };

    if proceed {
        if let Some(dir) = rd.config_dir {
            match rustdesk::enable_direct_server(&dir) {
                Ok(res) => {
                    let mut s = format!("enabled direct-server=Y in {}", res.config_path.display());
                    if let Some(hint) = res.permanent_password_hint {
                        s.push_str(&format!(" ({hint})"));
                    }
                    return Some(s);
                }
                Err(e) => return Some(format!("failed to enable direct-server: {e}")),
            }
        }
    }
    Some("direct-server remains disabled".into())
}

fn atty_interactive() -> bool {
    std::io::IsTerminal::is_terminal(&std::io::stdin())
}
