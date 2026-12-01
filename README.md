# TetherDesk (`tether`)

<p align="center">
  <strong>English</strong> | <a href="README_zh.md">简体中文</a>
</p>

**Zero-relay-cost, proxy-conflict-free encrypted P2P mesh** that links your personal or team devices across macOS, Linux, and Windows — unlocking **full-speed RustDesk Direct IP (`:21118`)**, **one-click SSH & IDE Remote-SSH (Antigravity / Cursor / VS Code)**, **zero-privilege Dev Tunnels**, and **auto-expiring ephemeral remote assistance**.

- **License**: MIT
- **One-Line Installer**: Installs **isolated EasyTier engine + RustDesk + TetherDesk Desktop & CLI** in one command (macOS / Ubuntu / Windows)
- **Manual Downloads**: [TetherDesk GitHub Releases](https://github.com/1PengYuyan1/TetherDesk/releases) (`.dmg` / `.deb` / `.AppImage` / `.msi` / `.exe`) · [RustDesk Official](https://rustdesk.com/) ([Releases](https://github.com/rustdesk/rustdesk/releases/latest))
- **Architecture**: Rust Cargo Workspace (`tether-core` pure library + `tether-cli` single binary + Tauri v2 Desktop App & System Tray)

---

## Preview

### My Devices (Encrypted P2P Direct · One-Click RustDesk, SSH, IDE & Dev Tunnels)

![TetherDesk Devices - P2P Direct](docs/screenshots/01-devices-connected.png)

### One-Click Network Onboarding & Ephemeral Remote Assist

| Create / Join Mesh Network | Zero-Sudo Quick Assist (Auto-Expire & Cleanup) |
| :---: | :---: |
| ![Create and Join Mesh](docs/screenshots/02-devices-onboarding.png) | ![Quick Assist](docs/screenshots/03-quick-assist.png) |

### Settings (macOS Liquid Glass & Gradient Themes · Bilingual · Launch at Login · Auto-Update)

![TetherDesk Settings](docs/screenshots/04-settings.png)

---

## Key Features

1. **One-Click Encrypted Mesh (`tether init` / `tether join`)**
   - Automatically fetches EasyTier public rendezvous nodes and **bypasses Clash / FlClash / Mihomo Fake-IP (`198.18.0.0/15`) via DoH** to probe real-IP TCP liveness;
   - Uses deterministic `blake3(network_name, peer_uri)` ranking so all devices converge without any central coordinator;
   - **Collision-resistant virtual IP allocation** via `blake3(hostname || machine_id)` + live post-join collision recovery;
   - Enables EasyTier **`latency_first` + `enable_kcp_proxy`** by default for responsive RustDesk (`:21118`) and SSH (`:22`) over lossy cross-ISP links;
   - Generates `tether://v1:...` tokens (optional Argon2id + ChaCha20-Poly1305 PIN encryption, optional TTL expiration, offline SVG & terminal QR codes, and `tether://` deep-link handling).

2. **Multi-Network Profiles & Private-Only Mode (`tether profile` / `--private-only`)**
   - Save and switch seamlessly between multiple meshes (personal, lab, team) without losing configurations;
   - Add your own self-hosted VPS EasyTier nodes (`--peer tcp://...`) and toggle **Private-Only mode** to disable public community relays completely.

3. **IDE Remote-SSH & Zero-Privilege Dev Tunnels (`tether open --ide` / `tether forward`)**
   - Losslessly syncs `~/.ssh/config` managed blocks with per-device remembered **SSH username, custom note, and default remote folder**;
   - One-click launch directly into **Antigravity / Cursor / VS Code Remote-SSH** (`tether open ubuntu-pc --ide cursor`);
   - Forward any remote TCP port (Jupyter `:8888`, Web `:3000`, Ollama `:11434`, Postgres `:5432`) to local `127.0.0.1` without `sudo`, with automatic restoration on reconnect.

4. **Ephemeral Zero-Privilege Remote Assist (`tether assist`)**
   - Runs EasyTier `--no-tun` + `--port-forward` to tunnel remote `:21118` to local `127.0.0.1:<port>` with **no `sudo`, no virtual NIC, and zero Clash/FlClash TUN conflict**;
   - Built-in **TTL auto-expiration** (default 2 hours, configurable) + RAII/trap cleanup that terminates the tunnel and restores `RustDesk2.toml` immediately on exit;
   - Generates self-contained one-click scripts for **macOS (`.command`), Linux (`.sh`), and Windows (`.ps1`)**.

5. **Hard Isolation & 6-Pillar Read-Only Diagnostics (`tether doctor [--fix]` / `tether logs`)**
   - Default `isolated` mode (`~/.tetherdesk/`, RPC `15899`, ports `11110/11111`, auto-picked free `10.127.x.0/24`) never interferes with existing production EasyTier services;
   - Full-platform parity across **macOS, Linux, and Windows** (locale-independent interface/firewall/proxy checks, Windows Terminal SSH, registry autostart);
   - Embedded live kernel log viewer and one-click official EasyTier engine upgrade with SHA-256 verification.

---

## Architecture Overview

```mermaid
flowchart LR
    CLI["tether CLI (clap + table + dialoguer)"] --> Core["tether-core (Pure Rust Library)"]
    Tauri["Tauri v2 Desktop App + Tray"] --> Core
    Core --> Config["config (Profiles, Device Prefs, Private Peers, IsolationGuard)"]
    Core --> Token["token (tether://v1 + PIN AEAD + TTL + Offline QR)"]
    Core --> Peers["peers (DoH Fake-IP Bypass + blake3 Rendezvous)"]
    Core --> ET["easytier (KCP/Latency-First, Live Reload, Concurrent Probe, Dev Tunnels)"]
    Core --> RD["rustdesk (Lossless toml_edit direct-server + Codec Check)"]
    Core --> IDE["ide + ssh (Antigravity/Cursor/VS Code Remote-SSH + Managed Block)"]
    Core --> Doc["doctor (6-Pillar Read-Only Diagnostics + Clash YAML)"]
```

See [docs/architecture.md](docs/architecture.md) for protocol and design details.

---

## Quick Start

### One-Line Install (EasyTier Engine + RustDesk + Desktop App & CLI)

All components download directly from official GitHub Releases with SHA-256 verification. Existing RustDesk / EasyTier configurations and passwords are **never overwritten**.

#### macOS (Apple Silicon / Intel) & Ubuntu / Debian (`x86_64` / `aarch64`)

```bash
curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash
```

> CLI + isolated engine only (skip Desktop App & RustDesk, zero `sudo`):
> ```bash
> curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash -s -- --cli-only
> ```

#### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex
```

> CLI + isolated engine only:
> ```powershell
> $env:TETHERDESK_CLI_ONLY="1"; irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex
> ```

### CLI Cheatsheet

```bash
# 1. Create a new encrypted mesh (with optional PIN, QR, or private VPS node)
tether init --name studio --pin --qr --no-tun
tether init --name corp --private-only --peer tcp://your-vps:11010 --no-tun

# 2. Join from another device
tether join 'tether://v1:...' --pin 123456 --no-tun

# 3. List online devices & connect via RustDesk, SSH, or IDE Remote-SSH
tether list
tether open ubuntu-pc                       # RustDesk full-speed direct IP
tether open ubuntu-pc --ssh                 # SSH terminal
tether open ubuntu-pc --ide cursor          # Cursor Remote-SSH (also: antigravity, vscode)

# 4. Zero-sudo Dev Tunnels (forward remote ports to 127.0.0.1)
tether forward add ubuntu-pc 8888 --label Jupyter
tether forward list
tether forward remove 127.0.0.1:8888

# 5. Switch saved network profiles & inspect kernel logs
tether profile list
tether profile use studio
tether logs -n 100

# 6. Ephemeral zero-sudo remote assistance (auto-expires after 2h by default)
tether assist host --ttl 3600 --output ./assist-target.ps1 --os windows
tether assist join 'tether://v1:...'

# 7. Diagnostics & peer refresh (live-reloads daemon preserving --no-tun)
tether doctor
tether doctor --fix
tether peers refresh --apply
```

---

## Security Principles

- **No password smuggling**: Pairing tokens never contain system or RustDesk passwords or SSH private keys; decoders hard-reject forbidden fields.
- **RustDesk password boundary**: Only toggles `direct-server = 'Y'` losslessly via `toml_edit` with backup; never reads or overwrites your RustDesk password.
- **Explicit SSH key consent**: Displays the `SHA256` fingerprint and requires explicit confirmation before adding any key to `authorized_keys`.
- **Time-bounded Assist**: Ephemeral assist tokens carry `expires_at` timestamps and automatically tear down sessions when TTL expires.
- **End-to-end supply chain verification**: Both EasyTier engine downloads and desktop self-updates verify official GitHub Release **SHA-256** digests before execution.
- **Zero proxy config tampering**: `doctor` only generates a copyable Clash/FlClash/Mihomo YAML snippet and never modifies proxy configs automatically.
