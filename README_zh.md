# TetherDesk (`tether`)

<p align="center">
  <a href="README.md">English</a> | <strong>简体中文</strong>
</p>

**免买中继服务器、零代理冲突、一键把个人和团队的多台设备组成加密 P2P 直连网络**（全支持 macOS / Linux / Windows），同时打通 **RustDesk 满速 IP 直连（21118）**、**SSH / IDE（Antigravity / Cursor / VS Code）一键远程开发**、**免提权 Dev Tunnels 端口转发**，并内置**免提权限时自动销毁远程协助**模式。

- **开源协议**：MIT
- **一键部署**：一条命令装齐 **运行环境（EasyTier 隔离引擎） + RustDesk + TetherDesk 桌面端 & CLI**，见下方 [macOS / Ubuntu / Windows 一键部署](#一键部署环境--rustdesk--tetherdesk-桌面端--cli)
- **手动下载**：[TetherDesk GitHub Releases](https://github.com/1PengYuyan1/TetherDesk/releases)（`.dmg` / `.deb` / `.AppImage` / `.msi` / `.exe`）· [RustDesk 官网](https://rustdesk.com/)（[Releases](https://github.com/rustdesk/rustdesk/releases/latest)）
- **架构演进**：Rust Cargo Workspace（`tether-core` 纯库 + `tether-cli` 单二进制 + Tauri v2 桌面端与系统托盘）

---

## 界面预览

### 我的设备（加密 P2P 直连 · 一键 RustDesk / SSH / IDE / 端口转发）

![TetherDesk 我的设备 - P2P 直连](docs/screenshots/01-devices-connected.png)

### 一键创建 / 加入网络 & 临时协助

| 创建 / 加入专属网络 | 免提权临时协助（限时自动销毁） |
| :---: | :---: |
| ![创建与加入网络](docs/screenshots/02-devices-onboarding.png) | ![临时协助](docs/screenshots/03-quick-assist.png) |

### 设置（macOS 液态玻璃与渐变主题 · 中英双语 · 全平台开机自启 · 自动更新）

![TetherDesk 设置](docs/screenshots/04-settings.png)

---

## 核心特性

1. **一键加密组网 & 抗丢包低延迟传输（`tether init` / `tether join`）**
   - 自动拉取 EasyTier 公共节点，**绕过 FlClash/Clash/Mihomo Fake-IP（`198.18.0.0/15`）通过 DoH 做真实 IP 握手探活**；
   - 基于 `blake3(network_name, peer_uri)` 确定性排序选出主汇合节点，无需中心协调服务器即可全网收敛；
   - **抗碰撞虚拟 IP 分配**：结合本机硬件指纹（`IOPlatformUUID` / `/etc/machine-id` / `MachineGuid`）与入网后冲突检测自动重分配，彻底解决同名设备撞 IP；
   - 默认启用 EasyTier **`latency_first` + `enable_kcp_proxy`**，显著优化跨运营商/弱网下 RustDesk（21118）与 SSH（22）的流畅度；
   - 生成 `tether://v1:...` 配对口令，支持 `--pin`（Argon2id + ChaCha20-Poly1305 AEAD）、`--ttl` 过期时间、**离线二维码（SVG / 终端 Unicode）** 与 `tether://` 深链接启动预填。

2. **多网络 Profile 切换 & 自建私人节点（`tether profile` / `--private-only`）**
   - 支持保存并在多个网络（个人、实验室、团队）之间一键切换，自动恢复对应网络配置与端口转发；
   - 支持添加自有 VPS EasyTier 私人节点，并可开启**纯私网模式**（彻底禁用公共社区中继）。

3. **IDE 一键 Remote-SSH & 免提权 Dev Tunnels（`tether open --ide` / `tether forward`）**
   - 并发探测全网设备连通性，**无损同步 `~/.ssh/config` 托管区块**，并支持为每台设备记忆 **SSH 用户名、备注名与默认远程目录**；
   - 卡片与 CLI 均支持一键拉起 **Antigravity / Cursor / VS Code Remote-SSH**；
   - 内置免提权自定义端口转发（Jupyter `:8888`、Web `:3000`、Ollama `:11434`、Postgres `:5432` 等），一键映射到本地 `127.0.0.1` 并自动持久化恢复。

4. **临时一键远程协助（`tether assist`）**
   - 基于 EasyTier `--no-tun` + `--port-forward` 将远端 `21118` 加密映射至本地 `127.0.0.1:<port>`；
   - **免 `sudo`、不创建虚拟网卡、完全免疫 Clash/FlClash TUN 冲突**；
   - 内置 **TTL 自动过期销毁**（默认 2 小时，可自定义 30 分钟 / 2 小时 / 6 小时），退出或到期时自动终止隧道并还原 `RustDesk2.toml`；
   - 一键导出 **macOS (`.command`) / Linux (`.sh`) / Windows (`.ps1`)** 零依赖引导脚本。

5. **硬隔离守卫、全平台支持与内核引擎面板（`tether doctor [--fix]` / `tether logs`）**
   - 默认 `isolated` 模式（`~/.tetherdesk/`、RPC `15899`、监听 `11110/11111`、避开已有网段），绝不干扰现有生产 EasyTier；
   - **完整支持 macOS / Linux / Windows**（含中文 Windows 区域无关网卡/防火墙/代理检测、`rustdesk.exe` 直连、Windows Terminal SSH、注册表自启）；
   - 桌面端内置 **EasyTier 实时内核日志** 与 **一键官方内核升级（SHA-256 校验 + 自动重载）**；
   - 刷新公共节点后自动热重载守护进程并保留 `--no-tun` 模式。

---

## 架构概览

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

详细协议与架构设计见 [docs/architecture.md](docs/architecture.md)。

---

## 快速开始

### 一键部署（环境 + RustDesk + TetherDesk 桌面端 & CLI）

一条命令自动完成以下 4 项安装（全部直连官方 GitHub Releases 并做 SHA-256 校验；**已有 RustDesk / EasyTier 配置绝不覆盖**）：

| 自动安装组件 | 说明 |
| :--- | :--- |
| **TetherDesk CLI (`tether`)** | 自动识别架构下载并校验 SHA-256，自动配置 `PATH` |
| **TetherDesk 桌面端** | macOS `/Applications/TetherDesk.app` · Ubuntu `.deb`（含全部依赖） · Windows 安装包 |
| **RustDesk 客户端** | 未安装时自动从官方渠道安装；已安装则原样保留，绝不改动密码 |
| **EasyTier 隔离运行环境** | 预装到 `~/.tetherdesk/bin/`，完全独立隔离，绝不触碰 `/etc/easytier` |

#### macOS（Apple Silicon / Intel）与 Ubuntu / Debian（`x86_64` / `aarch64`）

```bash
curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash
```

> 仅安装 CLI + 运行环境（跳过桌面端与 RustDesk，全程免 `sudo`）：
> ```bash
> curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash -s -- --cli-only
> ```

#### Windows（PowerShell）

```powershell
irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex
```

> 仅安装 CLI + 运行环境：
> ```powershell
> $env:TETHERDESK_CLI_ONLY="1"; irm https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.ps1 | iex
> ```

### 常用 CLI 命令

```bash
# 1. 创建加密网络（可选 PIN、终端二维码、自建私人节点/纯私网模式）
tether init --name studio --pin --qr --no-tun
tether init --name corp --private-only --peer tcp://your-vps:11010 --no-tun

# 2. 加入网络
tether join 'tether://v1:...' --pin 123456 --no-tun

# 3. 查看设备并一键连入 RustDesk / SSH / IDE Remote-SSH
tether list
tether open ubuntu-pc                     # 一键拉起 RustDesk 满速直连
tether open ubuntu-pc --ssh               # 进入 SSH 终端
tether open ubuntu-pc --ide antigravity   # 一键拉起 IDE Remote-SSH（支持 antigravity / cursor / vscode）

# 4. 免提权端口转发（Dev Tunnels）
tether forward add ubuntu-pc 8888 --label Jupyter
tether forward list
tether forward remove 127.0.0.1:8888

# 5. 多网络 Profile 切换与实时内核日志
tether profile list
tether profile use studio
tether logs -n 100

# 6. 临时一键远程协助（默认 2 小时自动过期销毁，支持导出 macOS / Linux / Windows 脚本）
tether assist host --ttl 3600 --output ./assist-target.ps1 --os windows
tether assist join 'tether://v1:...'

# 7. 全链路体检与节点热刷新（自动保留 --no-tun 模式）
tether doctor
tether doctor --fix
tether peers refresh --apply
```

---

## 安全原则

- **绝不携带密码**：配对口令只包含网格身份与可选 SSH **公钥**，解码器硬拒绝任何明文密码或私钥字段；
- **绝不覆盖 RustDesk 密码**：仅通过 `toml_edit` 无损设置 `direct-server = 'Y'` 并自动备份；
- **SSH 公钥显式确认**：导入 `authorized_keys` 前必须展示 `SHA256` 指纹并经交互确认；
- **临时协助限时自动销毁**：协助口令内嵌 `expires_at` 时间戳，到期自动销毁隧道并还原配置；
- **代理零破坏**：`doctor` 仅生成可复制的 YAML 规则，不自动改写 Clash/FlClash/Mihomo 配置；
- **全链路供应链校验**：EasyTier 内核组件与桌面端自更新安装包均直连官方 GitHub Releases 并强制执行 **SHA-256** 校验。
