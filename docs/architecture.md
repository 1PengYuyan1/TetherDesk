# TetherDesk Architecture

TetherDesk (`tether`) is a Rust Cargo Workspace structured so that **100% of core business logic lives inside `tether-core`** with zero terminal I/O coupling, enabling both `tether-cli` and the Tauri v2 desktop application to call the exact same functions and types directly.

## 1. Workspace Layout

```text
TetherDesk/
├── crates/
│   ├── tether-core/           # Pure library (no println!/stdin; structured plans & reports)
│   │   ├── config/            # TetherConfig, multi-network profiles, device_prefs, private peers, IsolationGuard
│   │   ├── token/             # tether://v1:... codec, Argon2id + ChaCha20-Poly1305 PIN AEAD, TTL expiry, offline QR
│   │   ├── peers/             # Community peer fetch, DoH Fake-IP bypass, deterministic blake3 rendezvous
│   │   ├── easytier/          # Official GitHub Releases downloader/upgrader, KCP/latency-first daemon, live reload,
│   │   │                      # IP collision recovery, concurrent device probing, Dev Tunnels & --no-tun assist guard
│   │   ├── rustdesk/          # Lossless toml_edit direct-server=Y, 21118 probe, NVENC/VideoToolbox/i444
│   │   ├── ssh/               # Lossless ~/.ssh/config managed block (with per-device User) & SHA256 authorized_keys
│   │   ├── ide/               # Antigravity / Cursor / VS Code detection & Remote-SSH CLI/URI launcher
│   │   ├── doctor/            # 6-pillar read-only diagnostics + interactive fix plan + Clash YAML snippet
│   │   ├── pack/              # Cross-platform one-line cmd & .command/.sh/.ps1 bootstrap/assist generators
│   │   └── platform/          # PlatformAdapter trait (full macOS, Linux, and locale-independent Windows adapters)
│   └── tether-cli/            # Single binary `tether` (clap, comfy-table, dialoguer, JSON mode)
├── apps/
│   └── tether-desktop/        # Tauri v2 desktop app + system tray + SHA-256 verified self-updater
└── scripts/
    ├── install.sh             # macOS / Ubuntu one-line installer
    ├── install.ps1            # Windows PowerShell one-line installer
    └── e2e-verify.sh          # Dual-machine isolated real-world verification script
```

## 2. Dual Runtime Mode & Isolation Guard

To prevent interfering with any existing EasyTier installation (`com.easytier.core`, `easytier.service`, `/etc/easytier/config.toml`, `10.126.126.0/24`):

| Resource | `system` Mode | `isolated` Mode (Default) |
| :--- | :--- | :--- |
| Data Directory | `/etc/easytier` | `~/.tetherdesk` (or `$TETHERDESK_HOME`) |
| EasyTier Instance Name | `default` | `tetherdesk` |
| RPC Portal | `127.0.0.1:15888` | `127.0.0.1:15899` |
| Listener Ports | `11010` / `11011` | `11110` / `11111` |
| Virtual Subnet | User/System (`10.126.126.0/24`) | Auto-picked free `10.127.x.0/24` (excludes `10.126.126.0/24` & `10.127.250.0/24`) |
| Service Unit | `com.easytier.core` / `easytier.service` | `com.tetherdesk.core` / `tetherdesk.service` |

`TetherConfig::validate_isolation()` hard-asserts these invariants before every config save, TOML render, or daemon spawn in `isolated` mode.

## 3. Collision-Resistant IP Allocation & Transport Tuning

- **Machine-fingerprinted deterministic member IP**: Joining devices compute `blake3(hostname || 0x00 || machine_id)` (using macOS `IOPlatformUUID`, Linux `/etc/machine-id`, Windows `MachineGuid`, or a persisted UUIDv4 at `~/.tetherdesk/node_id`) and linearly probe `.2 .. .250` to avoid collisions even when multiple machines share default hostnames.
- **Post-join collision recovery**: `easytier::reconcile_ip_collision` briefly inspects peer gossip after startup and automatically reassigns + reloads if another remote peer holds the same virtual IPv4.
- **Interactive transport tuning**: Generated `easytier.toml` enables `latency_first = true` and `enable_kcp_proxy = true` under `[flags]` by default (with backward-compatible `#[serde(default)]` deserialization), optimizing TCP-based RustDesk (`:21118`) and SSH (`:22`) over lossy links.

## 4. Pairing Token Format (`tether://v1:...`) & TTL

```text
tether://v1:<base64url(envelope)>

Plain envelope:     0x00 || zlib(json(TokenPayload))
PIN-AEAD envelope:  0x01 || salt[16] || nonce[12] || ChaCha20Poly1305(key, nonce, zlib(json(TokenPayload)))
                    where key = Argon2id(pin, salt, m=19MiB, t=2, p=1)
```

Security guarantees:
- **Zero password smuggling**: Decoder rejects tokens containing `password`, `rustdesk_password`, `system_password`, `ssh_private_key`, or `PRIVATE KEY` markers.
- **TTL expiration**: Optional `issued_at` and `expires_at` Unix timestamps are validated on decode; Assist tokens default to a 2-hour TTL with automatic background session teardown.
- **Explicit SSH key consent**: Initiator public keys (Ed25519/ECDSA/RSA) are never installed silently — `tether join` displays the `SHA256:...` fingerprint and requires confirmation.
- **Offline QR & Deep Links**: `token::render_qr_svg` and `token::render_qr_unicode` generate standards-compliant QR codes completely offline; launching the desktop app with a `tether://v1:...` argument pre-fills the matching Join/Assist view.

## 5. Fake-IP Bypass Probing, Private-Only Mode & Concurrent RPC

Under Clash / FlClash / Mihomo TUN Fake-IP mode:
1. Local DNS resolves even dead/NXDOMAIN hostnames to `198.18.0.0/15`, and local TUN accepts TCP `connect()` immediately (~0.5ms).
2. `tether-core::peers` detects `198.18.0.0/15` responses, resolves the true IPv4 via DNS-over-HTTPS (AliDNS / Cloudflare DoH), drops NXDOMAIN entries immediately, and performs a direct real-IP TCP liveness handshake probe.
3. Healthy nodes are ranked by `blake3(network_name || 0x00 || normalized_peer_uri)` to select deterministic primary rendezvous nodes, supplemented by local lowest-RTT healthy backups (or skipped completely when `private_only = true` with user-defined `custom_peers`).
4. `easytier::inspect_mesh_devices` queries EasyTier RPC off the Tokio async worker (`spawn_blocking`), fetches active port-forwards **once**, and probes all devices' RustDesk (`:21118`) and SSH (`:22`) ports concurrently via `tokio::task::JoinSet`.

## 6. Ephemeral Zero-Privilege Assist & Dev Tunnels (`--no-tun`)

```text
Helper (tether assist host)                      Target (tether assist join / .command / .sh / .ps1)
  easytier-core --no-tun --latency-first --enable-kcp-proxy
  VIP: 10.127.250.1/24                           VIP: 10.127.250.2/24
  --port-forward                                 Userspace TCP stack forwards
    tcp://127.0.0.1:21128/10.127.250.2:21118  ===>  127.0.0.1:21118 (RustDesk)
```

- Requires **no `sudo` / Administrator privileges**, creates **no TUN interface**, and has **zero conflict with FlClash / Clash TUN**.
- On `Ctrl+C`, window close, or TTL expiration, the RAII `AssistSessionGuard` (or shell `trap` / PowerShell `finally`) terminates the ephemeral process and restores `RustDesk2.toml` if modified.
- In Mesh mode, `easytier::add_custom_port_forward` / `remove_port_forward` / `restore_saved_forwards` reuse the same zero-privilege loopback forwarding mechanism for persistent Dev Tunnels (Jupyter, Web, Ollama, databases).
