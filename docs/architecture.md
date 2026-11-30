# TetherDesk Architecture

TetherDesk (`tether`) is a Rust Cargo Workspace structured so that **100% of business logic lives inside `tether-core`** with zero terminal I/O coupling, enabling Phase 2 (Tauri v2 desktop UI) to call the exact same functions and types directly.

## 1. Workspace Layout

```text
TetherDesk/
├── crates/
│   ├── tether-core/           # Pure library (no println!/stdin; structured plans & reports)
│   │   ├── config/            # TetherConfig, RuntimeMode (isolated/system), IsolationGuard
│   │   ├── token/             # tether://v1:... codec + Argon2id + ChaCha20-Poly1305 PIN AEAD
│   │   ├── peers/             # Community peer fetch, DoH Fake-IP bypass, deterministic blake3 rendezvous
│   │   ├── easytier/          # Official GitHub Releases downloader, mesh daemon & --no-tun assist guard
│   │   ├── rustdesk/          # Lossless toml_edit direct-server=Y, 21118 probe, NVENC/VideoToolbox/i444
│   │   ├── ssh/               # Lossless ~/.ssh/config managed block & SHA256 authorized_keys import
│   │   ├── doctor/            # 6-pillar read-only diagnostics + interactive fix plan + Clash YAML snippet
│   │   ├── pack/              # Cross-platform one-line cmd & .command/.sh bootstrap script generators
│   │   └── platform/          # PlatformAdapter trait (macOS, Linux, Windows Phase 2 stub)
│   └── tether-cli/            # Single binary `tether` (clap, comfy-table, dialoguer, JSON mode)
└── scripts/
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

## 3. Pairing Token Format (`tether://v1:...`)

```text
tether://v1:<base64url(envelope)>

Plain envelope:     0x00 || zlib(json(TokenPayload))
PIN-AEAD envelope:  0x01 || salt[16] || nonce[12] || ChaCha20Poly1305(key, nonce, zlib(json(TokenPayload)))
                    where key = Argon2id(pin, salt, m=19MiB, t=2, p=1)
```

Security guarantees:
- **Zero password smuggling**: Decoder rejects tokens containing `password`, `rustdesk_password`, `system_password`, `ssh_private_key`, or `PRIVATE KEY` markers.
- **Explicit SSH key consent**: Initiator public keys (Ed25519/ECDSA/RSA) are never installed silently — `tether join` displays the `SHA256:...` fingerprint and requires confirmation.

## 4. Fake-IP Bypass Probing & Deterministic Rendezvous

Under Clash / FlClash / Mihomo TUN Fake-IP mode:
1. Local DNS resolves even dead/NXDOMAIN hostnames to `198.18.0.0/15`, and local TUN accepts TCP `connect()` immediately (~0.5ms).
2. `tether-core::peers` detects `198.18.0.0/15` responses, resolves the true IPv4 via DNS-over-HTTPS (AliDNS / Cloudflare DoH), drops NXDOMAIN entries immediately, and performs a direct real-IP TCP liveness handshake probe.
3. Healthy nodes are ranked by `blake3(network_name || 0x00 || normalized_peer_uri)` to select deterministic primary rendezvous nodes (all devices in the same mesh converge on the same live servers without a central coordinator), supplemented by local lowest-RTT healthy backups.

## 5. Ephemeral Zero-Privilege Assist Mode (`--no-tun`)

```text
Helper Mac (tether assist host)                Target Machine (tether assist join / script)
  easytier-core --no-tun                         easytier-core --no-tun
  VIP: 10.127.250.1/24                           VIP: 10.127.250.2/24
  --port-forward                                 Userspace TCP stack forwards
    tcp://127.0.0.1:21128/10.127.250.2:21118  ===>  127.0.0.1:21118 (RustDesk)
```

- Requires **no `sudo`**, creates **no TUN interface**, and has **zero conflict with FlClash / Clash TUN**.
- On `Ctrl+C` or window close, the RAII `AssistSessionGuard` (or shell `trap cleanup EXIT INT TERM`) kills the ephemeral process and restores `RustDesk2.toml` if modified.
