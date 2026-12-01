# TetherDesk 抖音推广素材包（图文 + 短视频脚本）

## 一、推荐配图顺序（直接发抖音图文，共 5 张）

1. **图 1（首图封面，吸睛点击）**：`docs/promo/douyin-cover.jpg`
   - 苹果深空黑质感封面：「免费开源！RustDesk 不卡顿了 · 零服务器费用 · 14ms 直连 · 零代理冲突」
2. **图 2（痛点对比，留存拉满）**：`docs/promo/douyin-comparison.jpg`
   - 「裸用 RustDesk」 vs 「RustDesk + TetherDesk」直观对比卡片
3. **图 3（实机界面，展示直连延迟）**：`docs/screenshots/01-devices-connected.png`
   - 展示 MacBook 直连 `ubuntu-pc` 14.2ms / `mac-studio` 8.6ms，一键「远程桌面」+「打开终端」
4. **图 4（亮点功能：临时帮人）**：`docs/screenshots/03-quick-assist.png`
   - 一次性协助口令、免管理员密码、关窗彻底断开不留后门
5. **图 5（完成度背书：设置与开源）**：`docs/screenshots/04-settings.png`
   - 中英双语、开机自启、自动更新、GitHub Releases 开源直达

---

## 二、抖音爆款文案（3 套直接复制）

### 文案 A：图文种草爆款版（最推荐，收藏转发率最高）

**标题（选其一）：**
- 别再花钱买中继服务器了！我写了个开源小工具，RustDesk 直接跑出 14ms 满速
- 免费开源！解决 RustDesk 卡顿 + 开代理冲突 + 远程 SSH，一键全搞定

**正文：**
用过 RustDesk 远程控制电脑的应该都懂这 3 个痛点：
1️⃣ 免费版走海外公共中继，国内连回家经常 300ms 卡成 PPT；
2️⃣ 想不卡就得自己租云服务器、配端口、填 Key，一年好几百还麻烦；
3️⃣ 电脑开着代理软件（FlClash / Clash）经常打洞失败连不上。

所以我干脆用 Rust + Tauri 写了个免费开源工具 **TetherDesk**（MIT 协议）：
✅ **0 元免买服务器**：自动组建端到端加密 P2P 直连，实测 14ms、0% 丢包，画质跑满宽带
✅ **零代理冲突**：免提权用户态模式，一格 Clash / FlClash 规则都不用改
✅ **远程桌面 + 写代码通吃**：不仅一键直连 RustDesk，还自动同步 SSH，VS Code / Cursor / Antigravity 直接远程开发
✅ **临时帮朋友修电脑**：生成一次性协助口令，关掉窗口自动清理还原，绝不留后台后门

支持 macOS / Linux / Windows，完整代码和安装包全放 GitHub 开源了，觉得好用给个 Star 支持一下！

**标签：**
`#开源项目` `#RustDesk` `#远程控制` `#Mac软件推荐` `#效率工具` `#程序员日常` `#极客工具` `#免费软件`

---

### 文案 B：35 秒短视频口播脚本（适合录屏演示）

- **0–5 秒（强痛点钩子，配图 `douyin-cover.jpg`）**：
  「用 RustDesk 远程控家里电脑总卡成 PPT？别急着花钱买中继服务器，我刚开源了一个免费工具，14 毫秒满速直连！」
- **5–15 秒（录屏展示 `TetherDesk.app` 点击「创建网络 → 复制邀请码 → 远程桌面」）**：
  「不用买服务器、不用配路由，甚至电脑 24 小时开着代理软件也不用改一行规则。点一下生成邀请码，另一台电脑粘进去，直接点『远程桌面』就秒连上。」
- **15–25 秒（展示「临时协助」和「终端 SSH / IDE 远程开发」）**：
  「不只是看桌面，它还会把设备自动同步到 SSH，Cursor 和 VS Code 直接连上写代码。平时帮朋友临时修电脑，用这个『临时协助』模式，关窗口自动销毁通道，不留任何后门。」
- **25–35 秒（展示 GitHub 仓库与 Releases 页面）**：
  「Rust 写的，完全免费开源，macOS、Linux、Windows 安装包全在 GitHub Releases，仓库名看评论区置顶！」

---

### 文案 C：评论区置顶话术（防限流 + 引导 Star）

> 开源仓库在 GitHub 搜索：**`1PengYuyan1/TetherDesk`**（MIT 协议完全免费）
> Mac / Windows / Linux 安装包都在 Releases 页面直接下载。
> 如果遇到卡顿问题，软件里自带「网络体检」，会自动帮你查出来是不是 4:4:4 软编或者代理冲突。欢迎提 Issue 和 Star！
