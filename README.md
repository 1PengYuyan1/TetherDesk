# TetherDesk (`tether`)

**免买中继服务器、零代理冲突、一键把个人和团队的多台设备组成加密 P2P 直连网络**，同时打通 **RustDesk 满速 IP 直连（21118）** 与 **SSH / IDE（Antigravity / VS Code / Cursor）远程开发**，并内置**免提权临时一键远程协助**模式。

- **开源协议**：MIT
- **下载安装**：前往 [GitHub Releases](https://github.com/1PengYuyan1/TetherDesk/releases) 获取 macOS (`.dmg`) / Ubuntu & Linux (`.deb` / `.AppImage`) / Windows (`.msi`) 桌面客户端与全平台 CLI
- **前置搭配**：远程桌面需配合开源客户端 [RustDesk](https://rustdesk.com/)（见下方[三端一键安装命令](#0-前置依赖一键安装-rustdesk)）
- **架构演进**：Rust Cargo Workspace（`tether-core` 纯库 + `tether-cli` 单二进制 + Tauri v2 桌面端与系统托盘）

---

## 界面预览

### 我的设备（加密 P2P 直连 · 一键 RustDesk & SSH）

![TetherDesk 我的设备 - P2P 直连](docs/screenshots/01-devices-connected.png)

### 一键创建 / 加入网络 & 临时协助

| 创建 / 加入专属网络 | 免提权临时协助（关窗自动清理） |
| :---: | :---: |
| ![创建与加入网络](docs/screenshots/02-devices-onboarding.png) | ![临时协助](docs/screenshots/03-quick-assist.png) |

### 设置（中英双语 · 开机自启 · 自动更新 · GitHub Releases）

![TetherDesk 设置](docs/screenshots/04-settings.png)

---

## 核心特性

1. **一键加密组网（`tether init` / `tether join`）**
   - 自动从 EasyTier 公共节点源拉取节点，**绕过 FlClash/Clash Fake-IP（`198.18.0.0/15`）做真实 IP 握手探活**；
   - 基于 `blake3(network_name, peer_uri)` 确定性排序选出主汇合节点，无需中心协调服务器即可全网收敛；
   - 生成高熵加密凭证（强制 `enable_encryption = true`），输出 `tether://v1:...` 配对口令（支持 `--pin` 使用 Argon2id + ChaCha20-Poly1305 AEAD 加密）；
   - 官方 GitHub Releases 直连拉取 EasyTier 组件（不内置任何第三方加速镜像，尊重系统 `HTTPS_PROXY` / `ALL_PROXY`）。
2. **双模式安全隔离（`isolated` / `system`）**
   - 默认 `isolated` 模式：独立数据目录 `~/.tetherdesk/`、独立实例名 `tetherdesk`、独立 RPC `15899`、独立监听端口 `11110/11111`、自动避开已有网段（如 `10.126.126.0/24`），绝不干扰现有生产 EasyTier 服务。
3. **临时一键远程协助（`tether assist`）**
   - 基于 EasyTier `--no-tun` + `--port-forward` 将远端 `21118` 加密映射至本地 `127.0.0.1:<port>`；
   - **免 `sudo`、不创建虚拟网卡、完全免疫 Clash/FlClash TUN 冲突**；
   - 会话退出（`Ctrl+C` 或关闭窗口）时自动销毁隧道并还原临时配置，不留后台驻留与后门。
4. **RustDesk 与 SSH / IDE 无缝协同（`tether list` / `tether open` / `tether pack`）**
   - `tether list` 展示 P2P/Relay 路径、RTT、丢包、`21118` 与 `22` 连通性，并**无损同步 `~/.ssh/config` 托管区块**，不碰用户原有其他 Host；
   - 严格守住 RustDesk 安全边界：仅按需开启 `direct-server = 'Y'`，**绝不修改或覆盖现有 RustDesk 密码**；
   - `tether pack` 一键导出终端命令或双击运行引导脚本（`.command` / `.sh`）。
5. **全链路体检仪（`tether doctor [--fix]`）**
   - 默认纯只读零副作用，从 6 大维度输出红/黄/绿诊断报告（EasyTier 链路、公共节点健康、FlClash/Mihomo TUN 冲突、RustDesk 直连与防火墙、NVENC/VideoToolbox 与 `i444` 软编风险、Wayland/macOS 权限提示）；
   - 对代理软件**绝不强改配置文件**，仅输出可直接复制的 FlClash/Mihomo YAML 覆写片段。

---

## 架构概览

```mermaid
flowchart LR
    CLI["tether CLI (clap + table + dialoguer)"] --> Core["tether-core (Pure Rust Library)"]
    Tauri["Phase 2: Tauri v2 Desktop App"] -.-> Core
    Core --> Config["config (Isolated / System + Guard)"]
    Core --> Token["token (tether://v1 + Argon2id/AEAD)"]
    Core --> Peers["peers (DoH Fake-IP Bypass + blake3 Rendezvous)"]
    Core --> ET["easytier (Mesh Daemon & --no-tun Assist)"]
    Core --> RD["rustdesk (toml_edit direct-server + Codec Check)"]
    Core --> SSH["ssh (~/.ssh/config Managed Block + SHA256 Key)"]
    Core --> Doc["doctor (6-Pillar Read-Only Diagnostics)"]
```

详细协议与架构设计见 [docs/architecture.md](docs/architecture.md)。

---

## 快速开始

### 0. 前置依赖：一键安装 RustDesk

TetherDesk 负责**免服务器加密 P2P 组网与抗代理直连通道**，远程桌面画面需配合开源客户端 **RustDesk** 使用（无需自建 RustDesk 服务器）：

- **RustDesk 官网**：https://rustdesk.com/
- **RustDesk 官方下载页（GitHub Releases）**：https://github.com/rustdesk/rustdesk/releases/latest

各平台终端一键安装命令：

- **macOS（Homebrew）**
  ```bash
  brew install --cask rustdesk
  ```
- **Ubuntu / Debian（自动匹配 `x86_64` / `aarch64` 最新官方 `.deb`）**
  ```bash
  ARCH=$(uname -m) && URL=$(curl -fsSL https://api.github.com/repos/rustdesk/rustdesk/releases/latest | grep -oE "https://[^\"]+/rustdesk-[0-9.]+-${ARCH}\.deb" | head -n 1) && curl -fSL "$URL" -o /tmp/rustdesk.deb && sudo apt install -y /tmp/rustdesk.deb && rm -f /tmp/rustdesk.deb
  ```
- **Windows（PowerShell / 终端，Winget）**
  ```powershell
  winget install --id RustDesk.RustDesk -e
  ```

> 提示：被控端安装完 RustDesk 后只需按系统提示授予权限并设置访问密码；TetherDesk 会自动无损开启直连监听（`direct-server = 'Y'`），**绝不修改你的 RustDesk 密码**。

### 方式一：官方一键安装（TetherDesk CLI）

```bash
curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash
```

### 方式二：源码构建 CLI 与 Phase 2 Tauri v2 桌面端

```bash
# 1. 构建并安装 CLI (`tether`) 到 ~/.cargo/bin
cargo install --path crates/tether-cli

# 2. 构建并运行 Phase 2 桌面端（Tauri v2 + 系统托盘，直接复用 tether-core）
cd apps/tether-desktop/src-tauri
cargo build --release
./target/release/tether-desktop
```

### 1. 初始化加密网络（设备 A）

```bash
tether init --name studio --pin --no-service
```

### 2. 加入网络（设备 B）

```bash
tether join 'tether://v1:...' --pin 123456 --no-service
```

### 3. 查看设备并同步 SSH 配置

```bash
tether list
tether open ubuntu-pc         # 一键拉起 RustDesk 直连
tether open ubuntu-pc --ssh   # 直接进入 SSH 终端
```

### 4. 临时一键远程协助（零提权、零代理冲突）

```bash
# 协助方发起：
tether assist host --output ./assist-target.command

# 被协助方运行输出的命令或双击脚本：
tether assist join 'tether://v1:...'
```

### 5. 全链路体检与节点刷新

```bash
tether doctor
tether doctor --fix
tether peers refresh --apply
```

---

## 安全原则

- **绝不携带密码**：配对口令只包含临时/网格身份与可选 SSH **公钥**，解码器硬拒绝任何明文密码或私钥字段；
- **绝不覆盖 RustDesk 密码**：仅通过 `toml_edit` 无损设置 `direct-server = 'Y'` 并自动备份；
- **SSH 公钥显式确认**：导入 `authorized_keys` 前必须展示 `SHA256` 指纹并经交互确认；
- **代理零破坏**：`doctor` 仅生成可复制的 YAML 规则，不自动改写 Clash/FlClash/Mihomo 配置；
- **供应链纯净**：EasyTier 组件仅直连官方 GitHub Releases 下载并做 SHA256 校验。
