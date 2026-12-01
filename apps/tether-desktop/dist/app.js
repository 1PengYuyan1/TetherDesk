const invoke = window.__TAURI__?.core?.invoke;

const REPO_URL = "https://github.com/1PengYuyan1/TetherDesk";
const RELEASES_URL = "https://github.com/1PengYuyan1/TetherDesk/releases";

const I18N = {
  zh: {
    "brand.sub": "P2P 直连",
    "nav.mesh": "我的设备",
    "nav.assist": "临时协助",
    "nav.assistActive": "进行中",
    "nav.doctor": "网络体检",
    "nav.peers": "连接节点",
    "nav.settings": "设置",
    "status.offline": "未连接",
    "status.connected": "已连接",
    "status.onlineN": "在线 · {n} 台",
    "common.refresh": "刷新",
    "common.disconnect": "断开",
    "common.advanced": "高级选项",
    "common.auto": "自动",
    "common.close": "关闭",
    "common.copy": "复制",
    "common.copied": "已复制",
    "common.copyFail": "复制失败",
    "common.pinPlaceholder": "输入 6 位 PIN",
    "common.qrCode": "二维码",
    "mesh.title": "我的设备",
    "mesh.sub": "多台个人设备端到端加密直连",
    "spec.e2e": "端到端加密",
    "spec.zeroProxy": "零代理冲突",
    "spec.direct": "RustDesk + SSH 直连",
    "mesh.inviteBtn": "+ 邀请设备",
    "mesh.createTitle": "创建网络",
    "mesh.createDesc": "生成邀请码，供其他设备加入",
    "mesh.createBtn": "创建网络",
    "mesh.creating": "创建中…",
    "mesh.joinTitle": "加入网络",
    "mesh.joinDesc": "粘贴另一台设备的邀请码",
    "mesh.joinPlaceholder": "粘贴邀请码…",
    "mesh.joinBtn": "加入网络",
    "mesh.joining": "加入中…",
    "mesh.optName": "网络名称（可选）",
    "mesh.optIp": "固定 IP（可选）",
    "mesh.optCustomPeer": "私人节点 URI（可选）",
    "mesh.optPrivateOnly": "纯私网模式（禁用公共节点）",
    "mesh.optPin": "6 位 PIN 加密",
    "mesh.optNoTun": "零代理冲突模式（推荐）",
    "mesh.inviteReady": "邀请码已生成",
    "mesh.copyToken": "复制邀请码",
    "mesh.copyCmd": "复制终端命令",
    "mesh.waitingPeers": "本机已就绪，等待其他设备加入",
    "mesh.openDesktop": "远程桌面",
    "mesh.openSsh": "打开终端",
    "mesh.devicePrefsBtn": "SSH / 备注",
    "mesh.prefLabelPh": "设备备注（如：实验室 4090）",
    "mesh.prefUserPh": "SSH 用户名（如：ubuntu）",
    "mesh.prefDirPh": "默认远程目录（如：/home/ubuntu/code）",
    "mesh.prefSave": "保存并同步 SSH",
    "mesh.profilesLabel": "已保存网络：",
    "tunnels.title": "端口转发（Dev Tunnels）",
    "tunnels.sub": "免提权将远端 Jupyter / Web / Ollama / 数据库端口映射到本地 127.0.0.1",
    "tunnels.remotePortPh": "远端端口 (如 8888)",
    "tunnels.localPortPh": "本地端口 (自动)",
    "tunnels.labelPh": "标签 (如 Jupyter)",
    "tunnels.addBtn": "+ 添加映射",
    "tunnels.presets": "快捷预设：",
    "tunnels.empty": "暂无自定义端口转发，可在上方一键添加（重启自动恢复）",
    "tunnels.openWeb": "浏览器打开",
    "tunnels.remove": "移除",
    "kernel.title": "内核引擎与实时日志",
    "kernel.refreshLogs": "刷新日志",
    "kernel.upgradeBtn": "更新 EasyTier 内核",
    "kernel.upgrading": "更新中…",
    "kernel.emptyLogs": "点击「刷新日志」查看 EasyTier 内核输出",
    "peers.privateTitle": "自建私人节点 & 纯私网模式",
    "peers.privateDesc": "可添加自有 VPS EasyTier 节点（每行一条 URI），开启纯私网后不再连接公共节点",
    "peers.savePrivateBtn": "保存并重载",
    "peers.privateOnlyLabel": "纯私网模式（仅使用上方自定义节点，彻底禁用公共社区节点）",
    "mesh.rdOk": "远程桌面就绪",
    "mesh.rdOff": "未开 RustDesk",
    "mesh.sshOk": "SSH 就绪",
    "mesh.sshOff": "SSH 未开",
    "mesh.p2p": "直连",
    "mesh.relay": "中转",
    "mesh.sshKeyPrompt": "包含对方 SSH 公钥",
    "mesh.sshKeyAllow": "允许对方免密 SSH 登录本机",
    "assist.title": "临时协助",
    "assist.sub": "一次性直连，结束自动断开",
    "assist.endBtn": "结束协助",
    "assist.helperTag": "主控端",
    "assist.targetTag": "被控端",
    "assist.hostTitle": "协助他人",
    "assist.hostDesc": "生成一次性协助口令",
    "assist.hostBtn": "生成口令",
    "assist.hosting": "准备中…",
    "assist.joinTitle": "接受协助",
    "assist.joinDesc": "输入对方发来的口令",
    "assist.joinPlaceholder": "粘贴协助口令…",
    "assist.joinBtn": "接受协助",
    "assist.joining": "连接中…",
    "assist.optPort": "映射端口",
    "assist.optTtl": "自动过期时长",
    "assist.expiresIn": "剩余 {m} 分钟自动断开",
    "assist.readyHost": "协助通道已就绪",
    "assist.peerJoined": "对方已连上",
    "assist.peerWaiting": "等待对方输入口令…",
    "assist.copyToken": "复制口令",
    "assist.copyCmd": "复制终端命令",
    "assist.targetActive": "正在接受协助",
    "assist.targetActiveDesc": "点击右上角「结束协助」或退出软件即刻断开并还原配置。",
    "assist.scriptsSummary": "对方未安装软件？复制一键脚本",
    "doctor.title": "网络体检",
    "doctor.sub": "只读诊断直连、代理与硬编状态",
    "doctor.runBtn": "开始体检",
    "doctor.running": "体检中…",
    "doctor.rerunBtn": "重新体检",
    "doctor.empty": "点击「开始体检」检测网络与环境状态",
    "doctor.fixesTitle": "可修复项",
    "doctor.fixBtn": "修复",
    "doctor.yamlSummary": "代理软件放行规则（YAML）",
    "doctor.yamlHint": "不会自动修改你的代理配置，按需手动复制",
    "doctor.pass": "正常",
    "doctor.warn": "提示",
    "doctor.fail": "异常",
    "peers.title": "连接节点",
    "peers.sub": "自动优选，通常无需手动操作",
    "peers.probeBtn": "测速",
    "peers.applyBtn": "切换最优",
    "peers.colNode": "节点",
    "peers.colStatus": "状态",
    "peers.colRtt": "延迟",
    "peers.colNote": "说明",
    "peers.empty": "点击「测速」查看节点状态",
    "peers.alive": "可用",
    "peers.dead": "不可用",
    "peers.best": "优选主节点：",
    "settings.title": "设置",
    "settings.sub": "语言、自启动与版本更新",
    "settings.langTitle": "界面语言",
    "settings.langDesc": "切换中文或英文显示",
    "settings.autostartTitle": "开机自启动",
    "settings.autostartDesc": "登录系统时自动启动 TetherDesk",
    "settings.autoUpdateTitle": "自动检查更新",
    "settings.autoUpdateDesc": "启动时自动检测 GitHub Releases 新版本",
    "settings.versionTitle": "版本与更新",
    "settings.updateIdle": "点击检查是否有新版本",
    "settings.checkBtn": "检查更新",
    "settings.checking": "检查中…",
    "settings.updateNowBtn": "立即更新",
    "settings.updating": "下载中…",
    "settings.latest": "已是最新版本 (v{v})",
    "settings.foundUpdate": "发现新版本 v{latest}（当前 v{cur}）",
    "settings.releasesDesc": "查看历史版本、更新日志与全平台安装包",
    "settings.openReleasesBtn": "打开 Releases ↗",
    "settings.themeTitle": "渐变主题",
    "settings.themeDesc": "macOS 液态玻璃与光影背景氛围",
    "theme.obsidianMist": "曜黑银雾",
    "theme.auroraMidnight": "极光深空",
    "theme.titaniumDusk": "钛金暮光",
    "theme.deepSequoia": "碧海幽蓝",
    "mac.dockSub": "Apple Logo · 60fps",
    "mac.showcaseSub": "60fps RGB 光影 · 液态玻璃",
    "mac.showcaseHint": "点击任意处或按 Esc 返回界面",
    "toast.created": "网络已创建",
    "toast.joined": "已加入网络",
    "toast.stopped": "已断开连接",
    "toast.assistStarted": "协助口令已生成",
    "toast.assistJoined": "已接入协助通道",
    "toast.assistEnded": "协助已结束并清理",
    "toast.autostartOn": "已开启开机自启动",
    "toast.autostartOff": "已关闭开机自启动",
    "toast.saved": "设置已保存",
    "toast.openingRd": "正在打开 RustDesk…",
    "toast.openingSsh": "正在打开终端…",
  },
  en: {
    "brand.sub": "Direct P2P",
    "nav.mesh": "Devices",
    "nav.assist": "Assist",
    "nav.assistActive": "Live",
    "nav.doctor": "Diagnostics",
    "nav.peers": "Relay Nodes",
    "nav.settings": "Settings",
    "status.offline": "Offline",
    "status.connected": "Connected",
    "status.onlineN": "Online · {n}",
    "common.refresh": "Refresh",
    "common.disconnect": "Disconnect",
    "common.advanced": "Advanced",
    "common.auto": "Auto",
    "common.close": "Close",
    "common.copy": "Copy",
    "common.copied": "Copied",
    "common.copyFail": "Copy failed",
    "common.pinPlaceholder": "6-digit PIN",
    "common.qrCode": "QR Code",
    "mesh.title": "Devices",
    "mesh.sub": "End-to-end encrypted P2P mesh",
    "spec.e2e": "End-to-End Encrypted",
    "spec.zeroProxy": "Zero Proxy Conflict",
    "spec.direct": "RustDesk + SSH Direct",
    "mesh.inviteBtn": "+ Invite",
    "mesh.createTitle": "Create Network",
    "mesh.createDesc": "Generate an invite code for your devices",
    "mesh.createBtn": "Create Network",
    "mesh.creating": "Creating…",
    "mesh.joinTitle": "Join Network",
    "mesh.joinDesc": "Paste an invite code from another device",
    "mesh.joinPlaceholder": "Paste invite code…",
    "mesh.joinBtn": "Join Network",
    "mesh.joining": "Joining…",
    "mesh.optName": "Network name (optional)",
    "mesh.optIp": "Fixed IP (optional)",
    "mesh.optCustomPeer": "Private node URI (optional)",
    "mesh.optPrivateOnly": "Private-only mode (disable public nodes)",
    "mesh.optPin": "6-digit PIN encryption",
    "mesh.optNoTun": "Zero-proxy-conflict mode (recommended)",
    "mesh.inviteReady": "Invite Code Ready",
    "mesh.copyToken": "Copy Code",
    "mesh.copyCmd": "Copy CLI Command",
    "mesh.waitingPeers": "Ready — waiting for other devices to join",
    "mesh.openDesktop": "Remote Desktop",
    "mesh.openSsh": "Terminal SSH",
    "mesh.devicePrefsBtn": "SSH / Note",
    "mesh.prefLabelPh": "Device note (e.g. Lab 4090)",
    "mesh.prefUserPh": "SSH username (e.g. ubuntu)",
    "mesh.prefDirPh": "Default remote folder (e.g. /home/ubuntu/code)",
    "mesh.prefSave": "Save & Sync SSH",
    "mesh.profilesLabel": "Saved Networks:",
    "tunnels.title": "Port Forwarding (Dev Tunnels)",
    "tunnels.sub": "Map remote Jupyter / Web / Ollama / DB ports to local 127.0.0.1 without sudo",
    "tunnels.remotePortPh": "Remote port (e.g. 8888)",
    "tunnels.localPortPh": "Local port (auto)",
    "tunnels.labelPh": "Label (e.g. Jupyter)",
    "tunnels.addBtn": "+ Add Tunnel",
    "tunnels.presets": "Quick Presets:",
    "tunnels.empty": "No custom port forwards yet — add one above (auto-restored on reconnect)",
    "tunnels.openWeb": "Open Web",
    "tunnels.remove": "Remove",
    "kernel.title": "Kernel Engine & Live Logs",
    "kernel.refreshLogs": "Refresh Logs",
    "kernel.upgradeBtn": "Upgrade EasyTier Core",
    "kernel.upgrading": "Upgrading…",
    "kernel.emptyLogs": "Click Refresh Logs to inspect live EasyTier output",
    "peers.privateTitle": "Custom Private Nodes & Private-Only Mode",
    "peers.privateDesc": "Add your own VPS EasyTier node URIs (one per line); Private-Only disables public relays",
    "peers.savePrivateBtn": "Save & Reload",
    "peers.privateOnlyLabel": "Private-only mode (use ONLY custom nodes above, disable public community relays)",
    "mesh.rdOk": "RustDesk ready",
    "mesh.rdOff": "RustDesk off",
    "mesh.sshOk": "SSH ready",
    "mesh.sshOff": "SSH off",
    "mesh.p2p": "P2P",
    "mesh.relay": "Relay",
    "mesh.sshKeyPrompt": "Includes initiator SSH public key",
    "mesh.sshKeyAllow": "Allow passwordless SSH login from this key",
    "assist.title": "Quick Assist",
    "assist.sub": "One-time tunnel, auto-cleaned on exit",
    "assist.endBtn": "End Session",
    "assist.helperTag": "Helper",
    "assist.targetTag": "Recipient",
    "assist.hostTitle": "Help Someone",
    "assist.hostDesc": "Generate a one-time assist code",
    "assist.hostBtn": "Generate Code",
    "assist.hosting": "Starting…",
    "assist.joinTitle": "Receive Help",
    "assist.joinDesc": "Paste the helper's assist code",
    "assist.joinPlaceholder": "Paste assist code…",
    "assist.joinBtn": "Accept Assist",
    "assist.joining": "Connecting…",
    "assist.optPort": "Local forward port",
    "assist.optTtl": "Auto-expire after",
    "assist.expiresIn": "Auto-closes in {m}m",
    "assist.readyHost": "Assist Tunnel Ready",
    "assist.peerJoined": "Peer Connected",
    "assist.peerWaiting": "Waiting for peer…",
    "assist.copyToken": "Copy Code",
    "assist.copyCmd": "Copy CLI Command",
    "assist.targetActive": "Receiving Assistance",
    "assist.targetActiveDesc": "Click End Session or quit anytime to disconnect and restore settings.",
    "assist.scriptsSummary": "No app on target? Copy one-click script",
    "doctor.title": "Diagnostics",
    "doctor.sub": "Read-only check for P2P, proxy, and hardware codecs",
    "doctor.runBtn": "Run Check",
    "doctor.running": "Checking…",
    "doctor.rerunBtn": "Re-run",
    "doctor.empty": "Click Run Check to inspect network and system health",
    "doctor.fixesTitle": "Suggested Fixes",
    "doctor.fixBtn": "Fix",
    "doctor.yamlSummary": "Proxy Bypass Rules (YAML)",
    "doctor.yamlHint": "Proxy config is never modified automatically; copy manually if needed",
    "doctor.pass": "Pass",
    "doctor.warn": "Warn",
    "doctor.fail": "Fail",
    "peers.title": "Relay Nodes",
    "peers.sub": "Auto-selected; manual action rarely needed",
    "peers.probeBtn": "Probe",
    "peers.applyBtn": "Apply Best",
    "peers.colNode": "Node",
    "peers.colStatus": "Status",
    "peers.colRtt": "Latency",
    "peers.colNote": "Detail",
    "peers.empty": "Click Probe to test public handshake nodes",
    "peers.alive": "Alive",
    "peers.dead": "Offline",
    "peers.best": "Selected Primary: ",
    "settings.title": "Settings",
    "settings.sub": "Language, startup, and updates",
    "settings.langTitle": "Language",
    "settings.langDesc": "Switch between Chinese and English",
    "settings.autostartTitle": "Launch at Login",
    "settings.autostartDesc": "Start TetherDesk automatically when you sign in",
    "settings.autoUpdateTitle": "Auto-Check Updates",
    "settings.autoUpdateDesc": "Check GitHub Releases automatically on startup",
    "settings.versionTitle": "Version & Updates",
    "settings.updateIdle": "Check GitHub Releases for newer builds",
    "settings.checkBtn": "Check Updates",
    "settings.checking": "Checking…",
    "settings.updateNowBtn": "Update Now",
    "settings.updating": "Downloading…",
    "settings.latest": "Up to date (v{v})",
    "settings.foundUpdate": "v{latest} available (current v{cur})",
    "settings.releasesDesc": "Browse versions, changelogs, and installers",
    "settings.openReleasesBtn": "Open Releases ↗",
    "settings.themeTitle": "Gradient Theme",
    "settings.themeDesc": "macOS Liquid Glass & ambient backdrop mood",
    "theme.obsidianMist": "Obsidian Mist",
    "theme.auroraMidnight": "Aurora Midnight",
    "theme.titaniumDusk": "Titanium Dusk",
    "theme.deepSequoia": "Deep Sequoia",
    "mac.dockSub": "Apple Logo · 60fps",
    "mac.showcaseSub": "60fps RGB Timewarp · Liquid Glass",
    "mac.showcaseHint": "Click anywhere or press Esc to return",
    "toast.created": "Network created",
    "toast.joined": "Joined network",
    "toast.stopped": "Disconnected",
    "toast.assistStarted": "Assist code generated",
    "toast.assistJoined": "Connected to assist session",
    "toast.assistEnded": "Assist session ended cleanly",
    "toast.autostartOn": "Launch at login enabled",
    "toast.autostartOff": "Launch at login disabled",
    "toast.saved": "Settings saved",
    "toast.openingRd": "Opening RustDesk…",
    "toast.openingSsh": "Opening Terminal…",
  },
};

let currentLang = "zh";
let currentTheme = "obsidian-mist";
let currentSettings = null;
let latestOverview = null;
let latestUpdateInfo = null;
let currentInvite = { token: "", command: "", pin: null };

const MAC_THEMES = [
  {
    id: "obsidian-mist",
    i18nKey: "theme.obsidianMist",
    aura: "rgba(218, 224, 240, 0.18)",
    coreFillTop: "rgba(18, 20, 28, 0.22)",
    coreFillBottom: "rgba(6, 7, 11, 0.36)",
    rimRgb: "234, 238, 250",
    coreTint: "rgba(255, 255, 255, 0.96)",
    rgbWarm: "rgba(255, 142, 74, 0.30)",
    rgbCool: "rgba(110, 176, 255, 0.26)",
    ember: "rgba(255, 168, 86, 0.65)",
  },
  {
    id: "aurora-midnight",
    i18nKey: "theme.auroraMidnight",
    aura: "rgba(138, 168, 255, 0.26)",
    coreFillTop: "rgba(22, 30, 82, 0.22)",
    coreFillBottom: "rgba(9, 13, 38, 0.38)",
    rimRgb: "198, 218, 255",
    coreTint: "rgba(232, 242, 255, 0.98)",
    rgbWarm: "rgba(214, 126, 255, 0.34)",
    rgbCool: "rgba(74, 222, 255, 0.32)",
    ember: "rgba(214, 146, 255, 0.68)",
  },
  {
    id: "titanium-dusk",
    i18nKey: "theme.titaniumDusk",
    aura: "rgba(255, 198, 160, 0.22)",
    coreFillTop: "rgba(56, 38, 32, 0.22)",
    coreFillBottom: "rgba(19, 12, 11, 0.38)",
    rimRgb: "255, 228, 208",
    coreTint: "rgba(255, 246, 238, 0.98)",
    rgbWarm: "rgba(255, 142, 86, 0.36)",
    rgbCool: "rgba(226, 176, 248, 0.24)",
    ember: "rgba(255, 180, 108, 0.72)",
  },
  {
    id: "deep-sequoia",
    i18nKey: "theme.deepSequoia",
    aura: "rgba(98, 232, 218, 0.22)",
    coreFillTop: "rgba(16, 56, 62, 0.22)",
    coreFillBottom: "rgba(5, 20, 24, 0.38)",
    rimRgb: "190, 248, 240",
    coreTint: "rgba(234, 255, 250, 0.98)",
    rgbWarm: "rgba(255, 186, 112, 0.24)",
    rgbCool: "rgba(68, 242, 218, 0.36)",
    ember: "rgba(126, 248, 228, 0.66)",
  },
];

function getMacThemeMeta(id) {
  return MAC_THEMES.find((x) => x.id === id) || MAC_THEMES[0];
}

function updateThemeLabels() {
  const meta = getMacThemeMeta(currentTheme);
  const label = t(meta.i18nKey);
  const dockTitle = document.getElementById("dock-theme-name");
  if (dockTitle) dockTitle.textContent = label;
  const showcaseLabel = document.getElementById("showcase-theme-label");
  if (showcaseLabel) showcaseLabel.textContent = label;
}

function applyMacTheme(themeId, persist = false) {
  const meta = getMacThemeMeta(themeId);
  currentTheme = meta.id;
  document.body.dataset.macTheme = currentTheme;
  try {
    localStorage.setItem("tetherdesk_mac_theme", currentTheme);
  } catch {
    // ignore storage errors
  }
  document.querySelectorAll("#settings-theme-picker .theme-chip").forEach((el) => {
    el.classList.toggle("active", el.dataset.theme === currentTheme);
  });
  document.querySelectorAll("#dock-swatches .dock-swatch").forEach((el) => {
    el.classList.toggle("active", el.dataset.theme === currentTheme);
  });
  updateThemeLabels();

  if (persist && invoke) {
    invoke("update_settings", {
      req: { language: null, auto_update: null, autostart: null, theme: currentTheme },
    })
      .then((updated) => {
        currentSettings = updated;
      })
      .catch(() => {});
  }
}

function t(key, vars = {}) {
  const dict = I18N[currentLang] || I18N.zh;
  let str = dict[key] || I18N.zh[key] || key;
  for (const [k, v] of Object.entries(vars)) {
    str = str.replace(`{${k}}`, String(v));
  }
  return str;
}

function applyI18n() {
  document.documentElement.lang = currentLang === "en" ? "en" : "zh-CN";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPlaceholder);
  });
  document.querySelectorAll("#lang-segmented .seg-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });
  updateThemeLabels();
  if (latestOverview) renderOverview(latestOverview);
  if (latestUpdateInfo) renderUpdateInfo(latestUpdateInfo);
}

function showToast(msg, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.borderColor = isError ? "rgba(239,68,68,0.5)" : "rgba(255,255,255,0.18)";
  el.classList.remove("hidden");
  clearTimeout(showToast._timer);
  showToast._timer = setTimeout(() => el.classList.add("hidden"), 3400);
}

async function copyText(text, label) {
  try {
    await navigator.clipboard.writeText(text);
    showToast(label || t("common.copied"));
  } catch {
    showToast(t("common.copyFail"), true);
  }
}
window.copyText = copyText;

function escapeHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

// Sidebar navigation
document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`view-${btn.dataset.view}`).classList.add("active");
    if (btn.dataset.view === "doctor") refreshKernelLogs();
  });
});

// ===== OVERVIEW & MESH =====
async function refreshOverview(syncSsh = false) {
  if (!invoke) return;
  try {
    const data = await invoke("get_overview", { syncSsh });
    latestOverview = data;
    renderOverview(data);
  } catch (err) {
    showToast(String(err), true);
  }
}

function renderProfilesBar(profiles) {
  const bar = document.getElementById("profiles-bar");
  if (!bar) return;
  if (!profiles || profiles.length === 0) {
    bar.classList.add("hidden");
    return;
  }
  bar.classList.remove("hidden");
  bar.innerHTML =
    `<span class="muted small">${escapeHtml(t("mesh.profilesLabel"))}</span>` +
    profiles
      .map((p) => {
        const label = p.display_name ? `${p.display_name} (${p.network_name})` : p.network_name;
        const privTag = p.private_only ? " 🔒" : "";
        return `<span class="profile-pill ${p.is_active ? "active" : ""}" onclick="switchProfile('${escapeHtml(p.network_name)}')">
          <span>${escapeHtml(label)}${privTag}</span>
          <button type="button" class="profile-del" title="Delete" onclick="event.stopPropagation(); deleteProfile('${escapeHtml(p.network_name)}')">×</button>
        </span>`;
      })
      .join("");
}

function renderTunnelsPanel(data, remotes) {
  const sel = document.getElementById("tunnel-device-select");
  const listEl = document.getElementById("tunnels-list");
  if (!sel || !listEl) return;

  const prevVal = sel.value;
  if (remotes.length === 0) {
    sel.innerHTML = `<option value="">--</option>`;
  } else {
    sel.innerHTML = remotes
      .map((d) => `<option value="${escapeHtml(d.ipv4)}|${escapeHtml(d.hostname)}">${escapeHtml(d.hostname)} (${escapeHtml(d.ipv4)})</option>`)
      .join("");
    if (prevVal && [...sel.options].some((o) => o.value === prevVal)) {
      sel.value = prevVal;
    }
  }

  const fwds = data.custom_forwards || [];
  if (fwds.length === 0) {
    listEl.innerHTML = `<div class="muted small" style="padding: 6px 2px;">${escapeHtml(t("tunnels.empty"))}</div>`;
    return;
  }

  listEl.innerHTML = fwds
    .map(
      (f) => `<div class="tunnel-row">
        <div>
          <span class="badge ${f.active ? "pass" : "warn"}">${escapeHtml(f.label)}</span>
          <span class="mono small" style="margin-left: 8px;">${escapeHtml(f.local_bind)} → ${escapeHtml(f.remote_host)}:${f.remote_port}</span>
        </div>
        <div class="actions">
          <button class="btn secondary small-btn" onclick="copyText('${escapeHtml(f.local_bind)}')">${t("common.copy")}</button>
          <button class="btn secondary small-btn" onclick="openLocalTunnelWeb(${f.local_port})">${t("tunnels.openWeb")}</button>
          <button class="btn ghost small-btn" onclick="removeTunnel('${escapeHtml(f.local_bind)}', ${f.local_port})">${t("tunnels.remove")}</button>
        </div>
      </div>`
    )
    .join("");
}

const openPrefDrawers = new Set();

function renderOverview(data) {
  const running = Boolean(data.node && data.node.running);
  document.getElementById("mesh-status-dot").classList.toggle("online", running);
  document.getElementById("sidebar-status-text").textContent = running
    ? t("status.onlineN", { n: data.node.peer_count || 0 })
    : t("status.offline");

  renderProfilesBar(data.profiles || []);

  // Keep Private Peers editor synced when user isn't actively typing in it
  const customPeersEl = document.getElementById("custom-peers-input");
  const privToggle = document.getElementById("toggle-private-only");
  if (customPeersEl && document.activeElement !== customPeersEl) {
    customPeersEl.value = (data.custom_peers || []).join("\n");
  }
  if (privToggle && document.activeElement !== privToggle) {
    privToggle.checked = Boolean(data.private_only);
  }

  document.getElementById("mesh-onboarding").classList.toggle("hidden", running);
  document.getElementById("mesh-connected-area").classList.toggle("hidden", !running);
  document.getElementById("btn-invite-more").classList.toggle("hidden", !running);
  document.getElementById("btn-refresh-mesh").classList.toggle("hidden", !running);
  document.getElementById("btn-stop-mesh").classList.toggle("hidden", !running);

  if (running) {
    const modeTag = data.private_only ? "Private-Only" : data.node.no_tun ? "Zero-TUN" : "TUN";
    document.getElementById("connected-net-info").textContent =
      `${data.network_name || "-"} · ${data.hostname} · ${modeTag}`;

    const container = document.getElementById("devices-cards");
    const remotes = (data.devices || []).filter((d) => !d.is_local);
    const prefsMap = data.device_prefs || {};
    const ides = data.detected_ides || [
      { kind: "antigravity", name: "Antigravity", available: false },
      { kind: "cursor", name: "Cursor", available: false },
      { kind: "vscode", name: "VS Code", available: false },
    ];

    if (remotes.length === 0) {
      container.innerHTML = `<div class="card empty" style="grid-column: 1 / -1;">${escapeHtml(t("mesh.waitingPeers"))}</div>`;
    } else {
      container.innerHTML = remotes
        .map((d) => {
          const prefKey = (d.hostname || "").toLowerCase();
          const pref = prefsMap[prefKey] || {};
          const linkBadge = d.is_p2p
            ? `<span class="badge pass">${t("mesh.p2p")} · ${escapeHtml(d.rtt_ms)} ms</span>`
            : `<span class="badge warn">${t("mesh.relay")} · ${escapeHtml(d.rtt_ms)} ms</span>`;
          const rdTarget = d.rustdesk_target || d.ipv4;
          const rdState = d.rustdesk_21118 ? t("mesh.rdOk") : t("mesh.rdOff");
          const sshState = d.ssh_22 ? t("mesh.sshOk") : t("mesh.sshOff");
          const natNote = d.nat_type && d.nat_type !== "-" ? ` · ${escapeHtml(d.nat_type)}` : "";
          const titleText = pref.display_label
            ? `${escapeHtml(pref.display_label)} <span class="muted small mono">(${escapeHtml(d.hostname)})</span>`
            : escapeHtml(d.hostname);
          const sshUserNote = pref.ssh_user ? ` · ${escapeHtml(pref.ssh_user)}@${escapeHtml(d.ssh_alias)}` : "";
          const drawerOpen = openPrefDrawers.has(prefKey);
          const safeId = prefKey.replace(/[^a-z0-9_-]/g, "_");
          const ideButtons = ides
            .map(
              (ide) =>
                `<button type="button" class="ide-btn ${ide.available ? "detected" : ""}" onclick="openDeviceIde('${escapeHtml(d.ssh_alias)}', '${escapeHtml(d.hostname)}', '${escapeHtml(ide.kind)}')">${escapeHtml(ide.name)} ↗</button>`
            )
            .join("");

          return `
            <div class="device-card">
              <div class="device-top">
                <div>
                  <div class="device-name">${titleText}</div>
                  <div class="device-sublabel mono">${escapeHtml(d.ipv4)}${natNote}${sshUserNote}</div>
                </div>
                ${linkBadge}
              </div>
              <div class="device-meta">
                <span>${rdState}</span>
                <span>·</span>
                <span>${sshState}</span>
              </div>
              <div class="device-btns">
                <button class="btn primary" onclick="openDevice('${escapeHtml(rdTarget)}', false)">${t("mesh.openDesktop")}</button>
                <button class="btn secondary" onclick="openDevice('${escapeHtml(d.ssh_alias)}', true)">${t("mesh.openSsh")}</button>
                <button class="btn ghost small-btn" onclick="togglePrefDrawer('${escapeHtml(prefKey)}')">⚙ ${t("mesh.devicePrefsBtn")}</button>
              </div>
              <div class="ide-row">${ideButtons}</div>
              <div class="device-pref-drawer ${drawerOpen ? "" : "hidden"}" id="pref-drawer-${safeId}">
                <div class="device-pref-grid">
                  <input id="pref-label-${safeId}" type="text" value="${escapeHtml(pref.display_label || "")}" placeholder="${escapeHtml(t("mesh.prefLabelPh"))}" />
                  <input id="pref-user-${safeId}" type="text" value="${escapeHtml(pref.ssh_user || "")}" placeholder="${escapeHtml(t("mesh.prefUserPh"))}" />
                </div>
                <input id="pref-dir-${safeId}" type="text" value="${escapeHtml(pref.remote_dir || "")}" placeholder="${escapeHtml(t("mesh.prefDirPh"))}" />
                <div class="actions">
                  <button class="btn primary small-btn" onclick="saveDevicePrefUi('${escapeHtml(d.hostname)}', '${safeId}')">${t("mesh.prefSave")}</button>
                </div>
              </div>
            </div>`;
        })
        .join("");
    }

    renderTunnelsPanel(data, remotes);
  }

  renderAssistPanel(data.assist);
}

function showInviteBanner(token, command, pin) {
  currentInvite = { token, command, pin };
  const banner = document.getElementById("invite-banner");
  const pinEl = document.getElementById("invite-pin-line");
  const qrWrap = document.getElementById("invite-qr-wrap");
  document.getElementById("invite-code-text").textContent = token;
  if (qrWrap) {
    qrWrap.classList.add("hidden");
    qrWrap.innerHTML = "";
  }
  if (pin) {
    pinEl.classList.remove("hidden");
    pinEl.innerHTML = `PIN: <strong>${escapeHtml(pin)}</strong>`;
  } else {
    pinEl.classList.add("hidden");
  }
  banner.classList.remove("hidden");
}

document.getElementById("btn-close-invite").onclick = () =>
  document.getElementById("invite-banner").classList.add("hidden");
document.getElementById("btn-copy-invite-token").onclick = () => copyText(currentInvite.token);
document.getElementById("btn-copy-invite-cmd").onclick = () => copyText(currentInvite.command);
document.getElementById("btn-toggle-invite-qr").onclick = async () => {
  const qrWrap = document.getElementById("invite-qr-wrap");
  if (!qrWrap || !currentInvite.token) return;
  if (!qrWrap.classList.contains("hidden")) {
    qrWrap.classList.add("hidden");
    return;
  }
  try {
    const svg = await invoke("render_qr_svg", { content: currentInvite.token });
    qrWrap.innerHTML = svg;
    qrWrap.classList.remove("hidden");
  } catch (err) {
    showToast(String(err), true);
  }
};

document.getElementById("btn-invite-more").onclick = async () => {
  try {
    const res = await invoke("export_pack", { usePin: false });
    const match = res.command.match(/'([^']+)'/);
    showInviteBanner(match ? match[1] : res.command, res.command, res.pin);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openDevice = async (target, viaSsh) => {
  try {
    await invoke("open_device", { target, viaSsh });
    showToast(viaSsh ? t("toast.openingSsh") : t("toast.openingRd"));
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openDeviceIde = async (sshAlias, hostname, ideKind) => {
  try {
    const msg = await invoke("open_device_ide", {
      sshAlias,
      hostname,
      ideKind,
      remoteDir: null,
    });
    showToast(msg);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.togglePrefDrawer = (prefKey) => {
  if (openPrefDrawers.has(prefKey)) {
    openPrefDrawers.delete(prefKey);
  } else {
    openPrefDrawers.add(prefKey);
  }
  if (latestOverview) renderOverview(latestOverview);
};

window.saveDevicePrefUi = async (hostname, safeId) => {
  try {
    const displayLabel = document.getElementById(`pref-label-${safeId}`)?.value?.trim() || null;
    const sshUser = document.getElementById(`pref-user-${safeId}`)?.value?.trim() || null;
    const remoteDir = document.getElementById(`pref-dir-${safeId}`)?.value?.trim() || null;
    await invoke("save_device_pref", {
      req: {
        hostname,
        display_label: displayLabel,
        ssh_user: sshUser,
        remote_dir: remoteDir,
      },
    });
    openPrefDrawers.delete(hostname.toLowerCase());
    showToast(t("toast.saved"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.switchProfile = async (networkName) => {
  try {
    const msg = await invoke("switch_profile", { networkName });
    showToast(msg);
    await refreshOverview(true);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.deleteProfile = async (networkName) => {
  try {
    await invoke("delete_profile", { networkName });
    showToast(t("toast.saved"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openLocalTunnelWeb = async (port) => {
  try {
    await invoke("open_external_url", { url: `http://127.0.0.1:${port}` });
  } catch (err) {
    showToast(String(err), true);
  }
};

window.removeTunnel = async (bindAddr, localPort) => {
  try {
    await invoke("remove_custom_forward", { bindAddr, localPort });
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

document.querySelectorAll(".preset-chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    const rp = document.getElementById("tunnel-remote-port");
    const lbl = document.getElementById("tunnel-label");
    if (rp) rp.value = chip.dataset.rport || "";
    if (lbl) lbl.value = chip.dataset.label || "";
  });
});

document.getElementById("btn-add-tunnel")?.addEventListener("click", async () => {
  const selVal = document.getElementById("tunnel-device-select")?.value || "";
  const [remoteIp, remoteHost] = selVal.split("|");
  const remotePort = parseInt(document.getElementById("tunnel-remote-port")?.value || "", 10);
  const localRaw = document.getElementById("tunnel-local-port")?.value?.trim();
  const localPort = localRaw ? parseInt(localRaw, 10) : null;
  const label = document.getElementById("tunnel-label")?.value?.trim() || "";
  if (!remoteIp || !remotePort || remotePort < 1 || remotePort > 65535) {
    showToast("Please select a device and enter a valid remote port (1-65535)", true);
    return;
  }
  try {
    const res = await invoke("add_custom_forward", {
      req: {
        label,
        remote_host: remoteHost || remoteIp,
        remote_ip: remoteIp,
        remote_port: remotePort,
        local_port: localPort,
      },
    });
    document.getElementById("tunnel-remote-port").value = "";
    document.getElementById("tunnel-local-port").value = "";
    document.getElementById("tunnel-label").value = "";
    showToast(`${res.label}: ${res.local_bind}`);
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
});

document.getElementById("btn-refresh-mesh").onclick = async () => {
  await refreshOverview(true);
};

document.getElementById("btn-stop-mesh").onclick = async () => {
  try {
    await invoke("stop_mesh");
    document.getElementById("invite-banner").classList.add("hidden");
    showToast(t("toast.stopped"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

document.getElementById("btn-init-mesh").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("mesh.creating");
  try {
    const customPeerRaw = document.getElementById("init-custom-peer")?.value?.trim() || "";
    const customPeers = customPeerRaw
      ? customPeerRaw
          .split(/[\s,]+/)
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const res = await invoke("init_mesh", {
      req: {
        name: document.getElementById("init-name").value.trim() || null,
        subnet: null,
        fixed_ip: document.getElementById("init-ip").value.trim() || null,
        use_pin: document.getElementById("init-pin").checked,
        no_tun: document.getElementById("init-notun").checked,
        custom_peers: customPeers,
        private_only: Boolean(document.getElementById("init-private-only")?.checked),
      },
    });
    showInviteBanner(res.token, res.join_command, res.pin);
    showToast(t("toast.created"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("mesh.createBtn");
  }
};

async function checkJoinTokenInput() {
  const tokenStr = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  const pinWrap = document.getElementById("join-pin-wrap");
  const sshBox = document.getElementById("join-ssh-confirm");

  if (!tokenStr.startsWith("tether://")) {
    pinWrap.classList.add("hidden");
    sshBox.classList.add("hidden");
    return;
  }
  try {
    const p = await invoke("inspect_token", { tokenStr, pin });
    if (p.pin_required) {
      pinWrap.classList.remove("hidden");
      sshBox.classList.add("hidden");
    } else {
      if (!pin) pinWrap.classList.add("hidden");
      if (p.ssh_key_fingerprint) {
        sshBox.classList.remove("hidden");
        sshBox.innerHTML = `
          <div>${t("mesh.sshKeyPrompt")}</div>
          <div class="mono muted">${escapeHtml(p.ssh_key_fingerprint)}</div>
          <label class="checkbox">
            <input type="checkbox" id="accept-ssh-key-cb" />
            <span>${t("mesh.sshKeyAllow")}</span>
          </label>`;
      } else {
        sshBox.classList.add("hidden");
      }
    }
  } catch {
    // wait for complete input
  }
}

document.getElementById("join-token").addEventListener("input", checkJoinTokenInput);
document.getElementById("join-pin").addEventListener("input", checkJoinTokenInput);

document.getElementById("btn-join-mesh").onclick = async (e) => {
  const token = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  if (!token) return;

  const acceptCb = document.getElementById("accept-ssh-key-cb");
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("mesh.joining");
  try {
    await invoke("join_mesh", {
      req: {
        token,
        pin,
        fixed_ip: document.getElementById("join-ip").value.trim() || null,
        no_tun: document.getElementById("join-notun").checked,
        accept_ssh_key: Boolean(acceptCb && acceptCb.checked),
      },
    });
    document.getElementById("join-token").value = "";
    document.getElementById("join-pin").value = "";
    showToast(t("toast.joined"));
    await refreshOverview(true);
  } catch (err) {
    if (String(err).includes("PIN")) {
      document.getElementById("join-pin-wrap").classList.remove("hidden");
    }
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("mesh.joinBtn");
  }
};

// ===== ASSIST =====
function renderAssistPanel(assist) {
  const panel = document.getElementById("assist-active-panel");
  const setupCards = document.getElementById("assist-setup-cards");
  const stopBtn = document.getElementById("btn-stop-assist");
  const badge = document.getElementById("assist-badge");

  if (!assist || !assist.active) {
    panel.classList.add("hidden");
    setupCards.classList.remove("hidden");
    stopBtn.classList.add("hidden");
    badge.classList.add("hidden");
    return;
  }

  panel.classList.remove("hidden");
  setupCards.classList.add("hidden");
  stopBtn.classList.remove("hidden");
  badge.classList.remove("hidden");

  if (assist.role === "host") {
    const connBadge = assist.remote_connected
      ? `<span class="badge pass">${t("assist.peerJoined")}</span>`
      : `<span class="badge warn">${t("assist.peerWaiting")}</span>`;
    const ttlBadge = assist.expires_at
      ? `<span class="badge warn">${escapeHtml(
          t("assist.expiresIn", {
            m: Math.max(1, Math.ceil((assist.expires_at - Math.floor(Date.now() / 1000)) / 60)),
          })
        )}</span>`
      : "";
    panel.innerHTML = `
      <div class="card-header">
        <h3>${t("assist.readyHost")}</h3>
        <div class="actions">${ttlBadge}${connBadge}</div>
      </div>
      ${assist.pin ? `<div class="pin-banner">PIN: <strong>${escapeHtml(assist.pin)}</strong></div>` : ""}
      <div class="invite-body-split">
        <div style="flex: 1; min-width: 0;">
          <pre class="code-block">${escapeHtml(assist.token || "")}</pre>
          <div class="actions" style="margin-top: 10px;">
            <button class="btn primary" onclick="openDevice('${escapeHtml(assist.local_forward)}', false)">${t("mesh.openDesktop")}</button>
            <button class="btn secondary" id="btn-copy-assist-tok">${t("assist.copyToken")}</button>
            <button class="btn secondary" id="btn-copy-assist-cmd">${t("assist.copyCmd")}</button>
            <button class="btn secondary" id="btn-toggle-assist-qr">${t("common.qrCode")}</button>
          </div>
        </div>
        <div id="assist-qr-wrap" class="qr-box hidden"></div>
      </div>
      <details class="advanced">
        <summary>${t("assist.scriptsSummary")}</summary>
        <div class="actions" style="margin-top: 10px;">
          <button class="btn secondary small-btn" id="btn-copy-assist-mac">macOS (.command)</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-linux">Linux (.sh)</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-win">Windows (.ps1)</button>
        </div>
      </details>
    `;
    document.getElementById("btn-copy-assist-tok").onclick = () => copyText(assist.token || "");
    document.getElementById("btn-copy-assist-cmd").onclick = () => copyText(assist.join_command || "");
    document.getElementById("btn-toggle-assist-qr").onclick = async () => {
      const box = document.getElementById("assist-qr-wrap");
      if (!box || !assist.token) return;
      if (!box.classList.contains("hidden")) {
        box.classList.add("hidden");
        return;
      }
      try {
        box.innerHTML = await invoke("render_qr_svg", { content: assist.token });
        box.classList.remove("hidden");
      } catch (err) {
        showToast(String(err), true);
      }
    };
    document.getElementById("btn-copy-assist-mac").onclick = () => copyText(assist.macos_script || "");
    document.getElementById("btn-copy-assist-linux").onclick = () => copyText(assist.linux_script || "");
    document.getElementById("btn-copy-assist-win").onclick = () => copyText(assist.windows_script || "");
  } else {
    panel.innerHTML = `
      <div class="card-header">
        <h3>${t("assist.targetActive")}</h3>
        <span class="badge pass">${t("status.connected")}</span>
      </div>
      <p class="muted">${t("assist.targetActiveDesc")}</p>
    `;
  }
}

document.getElementById("assist-join-token").addEventListener("input", async () => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const wrap = document.getElementById("assist-pin-wrap");
  if (!tokenStr.startsWith("tether://")) {
    wrap.classList.add("hidden");
    return;
  }
  try {
    const p = await invoke("inspect_token", { tokenStr, pin: null });
    wrap.classList.toggle("hidden", !p.pin_required);
  } catch {
    wrap.classList.add("hidden");
  }
});

document.getElementById("btn-assist-host").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("assist.hosting");
  try {
    const port = parseInt(document.getElementById("assist-port").value, 10) || 21128;
    const usePin = document.getElementById("assist-pin").checked;
    const ttlMinutes = parseInt(document.getElementById("assist-ttl")?.value || "120", 10) || 120;
    const snap = await invoke("start_assist_host", { port, usePin, ttlMinutes });
    renderAssistPanel(snap);
    showToast(t("toast.assistStarted"));
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("assist.hostBtn");
  }
};

document.getElementById("btn-assist-join").onclick = async (e) => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const pin = document.getElementById("assist-join-pin").value.trim() || null;
  if (!tokenStr) return;

  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("assist.joining");
  try {
    const snap = await invoke("start_assist_join", { tokenStr, pin });
    renderAssistPanel(snap);
    showToast(t("toast.assistJoined"));
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("assist.joinBtn");
  }
};

document.getElementById("btn-stop-assist").onclick = async () => {
  await invoke("stop_assist");
  renderAssistPanel(null);
  showToast(t("toast.assistEnded"));
};

// ===== DOCTOR =====
async function runDoctorUi() {
  const btn = document.getElementById("btn-run-doctor");
  btn.disabled = true;
  btn.textContent = t("doctor.running");
  try {
    const rep = await invoke("run_doctor");
    const list = document.getElementById("doctor-checks");
    list.innerHTML = rep.checks
      .map((c) => {
        const cls = c.severity === "pass" ? "pass" : c.severity === "warn" ? "warn" : "fail";
        const label =
          c.severity === "pass" ? t("doctor.pass") : c.severity === "warn" ? t("doctor.warn") : t("doctor.fail");
        return `<div class="check-item">
          <div class="check-top">
            <span class="badge ${cls}">${label}</span>
            <strong>${escapeHtml(c.title)}</strong>
          </div>
          <div>${escapeHtml(c.summary)}</div>
          ${c.detail ? `<div class="muted small" style="margin-top:4px">${escapeHtml(c.detail)}</div>` : ""}
        </div>`;
      })
      .join("");

    const fixCard = document.getElementById("doctor-fixes-card");
    const fixList = document.getElementById("doctor-fixes-list");
    if (rep.fix_actions && rep.fix_actions.length > 0) {
      fixCard.classList.remove("hidden");
      fixList.innerHTML = rep.fix_actions
        .map(
          (f) => `<div class="fix-row">
            <span>${escapeHtml(f.description)}</span>
            <button class="btn primary small-btn" onclick="applyFix('${escapeHtml(f.kind)}')">${t("doctor.fixBtn")}</button>
          </div>`
        )
        .join("");
    } else {
      fixCard.classList.add("hidden");
    }

    const yamlCard = document.getElementById("doctor-yaml-card");
    if (rep.proxy_yaml_snippet) {
      yamlCard.classList.remove("hidden");
      document.getElementById("doctor-yaml").textContent = rep.proxy_yaml_snippet;
      document.getElementById("btn-copy-yaml").onclick = () => copyText(rep.proxy_yaml_snippet);
    } else {
      yamlCard.classList.add("hidden");
    }
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("doctor.rerunBtn");
  }
}

window.applyFix = async (kind) => {
  try {
    const msg = await invoke("apply_doctor_fix", { kind });
    showToast(msg);
    await runDoctorUi();
  } catch (err) {
    showToast(String(err), true);
  }
};
document.getElementById("btn-run-doctor").onclick = runDoctorUi;

// ===== PEERS =====
async function probePeersUi(apply) {
  const btn = apply
    ? document.getElementById("btn-apply-peers")
    : document.getElementById("btn-probe-peers");
  btn.disabled = true;
  try {
    const sel = await invoke("refresh_peers", { apply });
    const sum = document.getElementById("peers-summary");
    sum.classList.remove("hidden");
    sum.innerHTML = `<div><strong>${t("peers.best")}</strong><span class="mono">${escapeHtml(sel.primary.join(", "))}</span></div>`;

    const tbody = document.getElementById("peers-tbody");
    tbody.innerHTML = sel.probed
      .map((p) => {
        const badge = p.reachable
          ? `<span class="badge pass">${t("peers.alive")}</span>`
          : `<span class="badge fail">${t("peers.dead")}</span>`;
        return `<tr>
          <td class="mono">${escapeHtml(p.uri)}</td>
          <td>${badge}</td>
          <td class="mono">${p.rtt_ms != null ? `${p.rtt_ms.toFixed(0)} ms` : "-"}</td>
          <td class="muted small">${escapeHtml(p.reason)}</td>
        </tr>`;
      })
      .join("");
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
  }
}
document.getElementById("btn-probe-peers").onclick = () => probePeersUi(false);
document.getElementById("btn-apply-peers").onclick = () => probePeersUi(true);

// ===== PRIVATE PEERS, KERNEL LOGS & DEEP LINKS =====
document.getElementById("btn-save-private-peers")?.addEventListener("click", async () => {
  const raw = document.getElementById("custom-peers-input")?.value || "";
  const customPeers = raw
    .split(/[\r\n,]+/)
    .map((s) => s.trim())
    .filter(Boolean);
  const privateOnly = Boolean(document.getElementById("toggle-private-only")?.checked);
  try {
    const msg = await invoke("update_private_peers", {
      req: { custom_peers: customPeers, private_only: privateOnly },
    });
    showToast(msg);
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
});

async function refreshKernelLogs() {
  if (!invoke) return;
  try {
    const info = await invoke("get_kernel_info", { lines: 120 });
    const metaEl = document.getElementById("kernel-meta-line");
    if (metaEl) {
      metaEl.textContent = `EasyTier ${info.version || "(not installed)"} · ${info.log_path}`;
    }
    const flagsEl = document.getElementById("kernel-flags-row");
    if (flagsEl) {
      flagsEl.innerHTML = [
        `<span class="badge ${info.latency_first ? "pass" : "warn"}">latency_first=${info.latency_first}</span>`,
        `<span class="badge ${info.enable_kcp_proxy ? "pass" : "warn"}">kcp_proxy=${info.enable_kcp_proxy}</span>`,
        `<span class="badge ${info.no_tun ? "pass" : "warn"}">no_tun=${info.no_tun}</span>`,
      ].join("");
    }
    const logEl = document.getElementById("kernel-log-pre");
    if (logEl) {
      logEl.textContent = info.logs || "(No EasyTier log output yet)";
      logEl.scrollTop = logEl.scrollHeight;
    }
  } catch (err) {
    showToast(String(err), true);
  }
}

document.getElementById("btn-refresh-logs")?.addEventListener("click", refreshKernelLogs);
document.getElementById("btn-upgrade-kernel")?.addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("kernel.upgrading");
  try {
    const msg = await invoke("upgrade_easytier_core");
    showToast(msg);
    await refreshKernelLogs();
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("kernel.upgradeBtn");
  }
});

async function handlePendingDeeplink() {
  if (!invoke) return;
  try {
    const link = await invoke("get_pending_deeplink");
    if (!link || !link.startsWith("tether://")) return;
    let isAssist = false;
    try {
      const preview = await invoke("inspect_token", { tokenStr: link, pin: null });
      isAssist = preview.mode === "assist";
    } catch {
      // PIN-protected or unknown mode -> default to Mesh Join view
    }
    const viewName = isAssist ? "assist" : "mesh";
    document.querySelectorAll(".nav-btn").forEach((b) => {
      b.classList.toggle("active", b.dataset.view === viewName);
    });
    document.querySelectorAll(".view").forEach((v) => {
      v.classList.toggle("active", v.id === `view-${viewName}`);
    });
    if (isAssist) {
      const input = document.getElementById("assist-join-token");
      if (input) {
        input.value = link;
        input.dispatchEvent(new Event("input"));
      }
    } else {
      const input = document.getElementById("join-token");
      if (input) {
        input.value = link;
        input.dispatchEvent(new Event("input"));
      }
    }
  } catch {
    // ignore
  }
}

handlePendingDeeplink();

// ===== SETTINGS, LANGUAGE, AUTOSTART & GITHUB RELEASES UPDATER =====
async function loadSettings() {
  if (!invoke) {
    applyI18n();
    return;
  }
  try {
    const s = await invoke("get_settings");
    currentSettings = s;
    currentLang = s.language === "en" ? "en" : "zh";
    if (s.theme) {
      applyMacTheme(s.theme, false);
    }
    document.getElementById("toggle-autostart").checked = Boolean(s.autostart);
    document.getElementById("toggle-autoupdate").checked = Boolean(s.auto_update);
    document.getElementById("sidebar-version").textContent = `v${s.version}`;
    document.getElementById("settings-version-chip").textContent = `v${s.version}`;
    applyI18n();

    if (s.auto_update) {
      checkUpdates(true);
    }
  } catch {
    applyI18n();
  }
}

document.querySelectorAll("#lang-segmented .seg-btn").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const lang = btn.dataset.lang;
    currentLang = lang;
    applyI18n();
    try {
      currentSettings = await invoke("update_settings", {
        req: { language: lang, auto_update: null, autostart: null, theme: null },
      });
      showToast(t("toast.saved"));
    } catch (err) {
      showToast(String(err), true);
    }
  });
});

document.getElementById("toggle-autostart").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  try {
    currentSettings = await invoke("update_settings", {
      req: { language: null, auto_update: null, autostart: checked, theme: null },
    });
    e.target.checked = Boolean(currentSettings.autostart);
    showToast(checked ? t("toast.autostartOn") : t("toast.autostartOff"));
  } catch (err) {
    e.target.checked = !checked;
    showToast(String(err), true);
  }
});

document.getElementById("toggle-autoupdate").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  try {
    currentSettings = await invoke("update_settings", {
      req: { language: null, auto_update: checked, autostart: null, theme: null },
    });
    showToast(t("toast.saved"));
  } catch (err) {
    e.target.checked = !checked;
    showToast(String(err), true);
  }
});

function renderUpdateInfo(info) {
  const txt = document.getElementById("update-status-text");
  const updateBtn = document.getElementById("btn-do-update");
  const dot = document.getElementById("update-dot");

  if (info.has_update) {
    txt.textContent = t("settings.foundUpdate", {
      latest: info.latest_version,
      cur: info.current_version,
    });
    updateBtn.classList.remove("hidden");
    dot.classList.remove("hidden");
  } else {
    txt.textContent = t("settings.latest", { v: info.current_version });
    updateBtn.classList.add("hidden");
    dot.classList.add("hidden");
  }
}

async function checkUpdates(silent = false) {
  const btn = document.getElementById("btn-check-update");
  if (!silent) {
    btn.disabled = true;
    btn.textContent = t("settings.checking");
  }
  try {
    const info = await invoke("check_for_updates");
    latestUpdateInfo = info;
    renderUpdateInfo(info);
    if (!silent) {
      showToast(
        info.has_update
          ? t("settings.foundUpdate", { latest: info.latest_version, cur: info.current_version })
          : t("settings.latest", { v: info.current_version })
      );
    }
  } catch (err) {
    if (!silent) showToast(String(err), true);
  } finally {
    if (!silent) {
      btn.disabled = false;
      btn.textContent = t("settings.checkBtn");
    }
  }
}

document.getElementById("btn-check-update").onclick = () => checkUpdates(false);

document.getElementById("btn-do-update").onclick = async (e) => {
  if (!latestUpdateInfo) return;
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("settings.updating");
  try {
    const msg = await invoke("perform_update", {
      downloadUrl: latestUpdateInfo.download_url,
      releaseUrl: latestUpdateInfo.release_url,
      expectedSha256: latestUpdateInfo.asset_sha256 || null,
    });
    showToast(msg);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("settings.updateNowBtn");
  }
};

async function openExternal(url) {
  try {
    await invoke("open_external_url", { url });
  } catch (err) {
    showToast(String(err), true);
  }
}

document.getElementById("btn-open-releases").onclick = () => openExternal(RELEASES_URL);
document.getElementById("btn-sidebar-releases").onclick = () => openExternal(RELEASES_URL);
document.getElementById("btn-open-repo").onclick = () => openExternal(REPO_URL);

// ===== PLATFORM CHROME (macOS LIQUID GLASS & LINUX FRAMELESS) =====
function updateMaximizeIcon(isMaximized) {
  document.body.classList.toggle("window-maximized", Boolean(isMaximized));
  document.getElementById("icon-win-max")?.classList.toggle("hidden", Boolean(isMaximized));
  document.getElementById("icon-win-restore")?.classList.toggle("hidden", !isMaximized);
}

let macExperienceInitialized = false;

function initMacExperience() {
  if (macExperienceInitialized) return;
  macExperienceInitialized = true;

  document.body.classList.add("platform-macos");

  // Restore saved gradient theme immediately (before async settings resolve)
  let initialTheme = currentTheme;
  try {
    const saved = localStorage.getItem("tetherdesk_mac_theme");
    if (saved) initialTheme = saved;
  } catch {
    // ignore
  }
  applyMacTheme(initialTheme, false);

  // Settings theme picker & floating dock theme swatches
  const bindThemeButtons = (selector) => {
    document.querySelectorAll(selector).forEach((btn) => {
      btn.addEventListener("click", () => {
        applyMacTheme(btn.dataset.theme, true);
      });
    });
  };
  bindThemeButtons("#settings-theme-picker .theme-chip");
  bindThemeButtons("#dock-swatches .dock-swatch");

  const cycleTheme = (delta) => {
    const idx = MAC_THEMES.findIndex((x) => x.id === currentTheme);
    const next = MAC_THEMES[(idx + delta + MAC_THEMES.length) % MAC_THEMES.length];
    applyMacTheme(next.id, true);
  };
  document.getElementById("btn-theme-prev")?.addEventListener("click", () => cycleTheme(-1));
  document.getElementById("btn-theme-next")?.addEventListener("click", () => cycleTheme(1));

  // Cursor-tracking Apple Liquid Glass glare on glass cards
  document.addEventListener(
    "pointermove",
    (e) => {
      const card = e.target?.closest?.(".card, .device-card");
      if (!card) return;
      const rect = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - rect.left}px`);
      card.style.setProperty("--my", `${e.clientY - rect.top}px`);
    },
    { passive: true }
  );

  // Showcase mode toggle (fades cards so the 60fps glowing Apple ↔ Finder logo takes center stage)
  let showcaseActive = false;
  const setShowcase = (active) => {
    showcaseActive = Boolean(active);
    document.body.classList.toggle("mac-showcase", showcaseActive);
  };
  document.getElementById("btn-sidebar-logo")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-toggle")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-expand")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("mac-showcase-overlay")?.addEventListener("click", () => {
    setShowcase(false);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && showcaseActive) {
      setShowcase(false);
    }
  });

  // Pause / play motion control
  let motionPaused = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches || false;
  const syncMotionIcons = () => {
    document.getElementById("icon-motion-pause")?.classList.toggle("hidden", motionPaused);
    document.getElementById("icon-motion-play")?.classList.toggle("hidden", !motionPaused);
  };
  syncMotionIcons();
  document.getElementById("btn-logo-motion")?.addEventListener("click", () => {
    motionPaused = !motionPaused;
    syncMotionIcons();
  });

  // ===== 60fps BACKDROP-STYLE APPLE LOGO ↔ FINDER FACE ORBITAL ECLIPSE ENGINE =====
  // Faithfully mirrors Backdrop's 13.2s 60fps RGB-timewarp loop:
  //   Act 1 (0.0s–6.2s): Glowing bitten Apple Logo with orbital rim-light sweep
  //   Pause (6.2s–6.7s): Velvet eclipse beat
  //   Act 2 (6.7s–12.7s): Sculpted Finder smiling face with right-to-left light sweep & split-chin line
  //   Pause (12.7s–13.2s): Seamless loop back to Apple Logo
  const showcaseCanvas = document.getElementById("mac-logo-canvas");
  const sidebarCanvas = document.getElementById("mac-sidebar-logo-canvas");
  const miniCanvas = document.getElementById("mac-mini-logo-canvas");
  if (!sidebarCanvas && !showcaseCanvas) return;

  const showcaseCtx = showcaseCanvas ? showcaseCanvas.getContext("2d") : null;
  const sidebarCtx = sidebarCanvas ? sidebarCanvas.getContext("2d") : null;
  const miniCtx = miniCanvas ? miniCanvas.getContext("2d") : null;

  // Canonical Apple logo SVG geometry (viewBox 0 0 814 1000, centered at 407, 515)
  const APPLE_BODY_PATH = new Path2D(
    "M 788.1 340.9 c -5.8 4.5 -108.2 62.2 -108.2 190.5 c 0 148.4 130.3 200.9 134.2 202.2 c -0.6 3.2 -20.7 71.9 -68.7 141.9 c -42.8 61.6 -87.5 123.1 -155.5 123.1 s -85.5 -39.5 -164 -39.5 c -76.5 0 -103.7 40.8 -165.9 40.8 s -105.6 -57.1 -155.5 -127.4 C 46.7 790.7 0 663 0 541.8 c 0 -194.4 126.4 -297.5 250.8 -297.5 c 66.1 0 121.2 43.4 162.7 43.4 c 39.5 0 101.1 -46 176.3 -46 c 28.5 0 130.9 2.6 198.3 99.2 z"
  );
  const APPLE_LEAF_PATH = new Path2D(
    "M 554.1 159.4 c 31.1 -36.9 53.1 -88.1 53.1 -139.3 c 0 -7.1 -0.6 -14.3 -1.9 -20.1 c -50.6 1.9 -110.8 33.7 -147.1 75.8 c -28.5 32.4 -55.1 83.6 -55.1 135.5 c 0 7.8 1.3 15.6 1.9 18.1 c 3.2 0.6 8.4 1.3 13.6 1.3 c 45.4 0 102.5 -30.4 135.5 -71.3 z"
  );

  let width = 1060;
  let height = 700;
  let sbW = 202;
  let sbH = 152;
  let dpr = Math.min(window.devicePixelRatio || 1, 2);

  const resize = () => {
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    width = window.innerWidth;
    height = window.innerHeight;
    if (showcaseCanvas) {
      showcaseCanvas.width = Math.max(1, Math.round(width * dpr));
      showcaseCanvas.height = Math.max(1, Math.round(height * dpr));
    }
    if (sidebarCanvas) {
      const rect = sidebarCanvas.getBoundingClientRect();
      sbW = Math.max(140, Math.round(rect.width || 202));
      sbH = Math.max(100, Math.round(rect.height || 152));
      sidebarCanvas.width = Math.max(1, Math.round(sbW * dpr));
      sidebarCanvas.height = Math.max(1, Math.round(sbH * dpr));
    }
  };
  resize();
  window.addEventListener("resize", resize);

  // Smooth cursor parallax state
  let targetMouseX = 0;
  let targetMouseY = 0;
  let mouseX = 0;
  let mouseY = 0;
  window.addEventListener(
    "pointermove",
    (e) => {
      targetMouseX = (e.clientX / Math.max(1, width) - 0.5) * 2;
      targetMouseY = (e.clientY / Math.max(1, height) - 0.5) * 2;
    },
    { passive: true }
  );

  const CYCLE_DURATION = 13.2;
  // Start inside Act 1 so the iconic glowing Apple Logo greets the user immediately
  let simTime = 1.85;
  let lastTs = performance.now();
  let lastPhaseName = "";

  function clamp01(v) {
    return v < 0 ? 0 : v > 1 ? 1 : v;
  }

  function smoothstep(edge0, edge1, x) {
    const t = clamp01((x - edge0) / (edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  // ---- ACT 1 RENDERER: ORBITAL ECLIPSE APPLE LOGO ----
  function drawEclipseApple(c, cx, cy, R, p, vis, palette, isMini) {
    if (vis <= 0.005) return;

    // Orbital light rotates smoothly around the apple perimeter across Act 1
    // p=0: right/bottom-left spark -> p=0.45: top & right bite -> p=0.72: luminous left cheek -> p=1: eclipse out
    const angle = 0.25 + p * Math.PI * 1.95;
    const lx = Math.cos(angle);
    const ly = Math.sin(angle);
    const scale = R / 470;

    c.save();
    c.translate(cx, cy);
    c.globalAlpha = vis;

    // 1. Soft directional outer halo (strongest along the lit cheek, like Backdrop frames 5–7)
    if (!isMini) {
      const hx = lx * R * 0.44;
      const hy = ly * R * 0.36;
      const haloGrad = c.createRadialGradient(hx, hy, R * 0.12, hx, hy, R * 1.48);
      haloGrad.addColorStop(0, palette.aura);
      haloGrad.addColorStop(0.42, "rgba(255, 255, 255, 0.08)");
      haloGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = haloGrad;
      c.beginPath();
      c.arc(hx, hy, R * 1.48, 0, Math.PI * 2);
      c.fill();
    }

    // Transform into Apple SVG path coordinate space centered on (407, 515)
    c.save();
    c.scale(scale, scale);
    c.translate(-407, -515);

    // Directional linear gradient spanning across the Apple silhouette along orbital light vector
    const gSpan = 560;
    const gStartX = 407 - lx * gSpan;
    const gStartY = 515 - ly * gSpan;
    const gEndX = 407 + lx * gSpan;
    const gEndY = 515 + ly * gSpan;

    // During reveal/fade, narrow the lit arc so it emerges & recedes like an eclipse
    const arcTightness = 0.14 + 0.86 * vis;

    const makeRimGrad = (alphaPeak, alphaMid, alphaOpposite) => {
      const g = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
      g.addColorStop(0, `rgba(${palette.rimRgb}, ${alphaOpposite * arcTightness})`);
      g.addColorStop(0.32, `rgba(${palette.rimRgb}, 0.02)`);
      g.addColorStop(0.66, `rgba(${palette.rimRgb}, ${alphaMid * arcTightness})`);
      g.addColorStop(1, `rgba(255, 255, 255, ${alphaPeak})`);
      return g;
    };

    // 2. Feathered outer bloom around the Apple silhouette
    c.save();
    c.strokeStyle = makeRimGrad(0.58, 0.22, 0.14);
    c.lineWidth = 42;
    c.lineJoin = "round";
    c.shadowColor = `rgba(${palette.rimRgb}, 0.85)`;
    c.shadowBlur = isMini ? 8 : 34 * scale * 4;
    c.stroke(APPLE_BODY_PATH);
    c.stroke(APPLE_LEAF_PATH);
    c.restore();

    // 3. RGB Timewarp Chromatic Dispersion Fringe (warm amber lag + cool blue-violet lead)
    const warpPx = (isMini ? 7 : 12) * (0.65 + 0.55 * (1 - vis));
    const drawChromatic = (ox, oy, color) => {
      c.save();
      c.translate(ox, oy);
      c.globalCompositeOperation = "lighter";
      c.strokeStyle = color;
      c.lineWidth = 18;
      c.shadowColor = color;
      c.shadowBlur = isMini ? 4 : 18;
      c.stroke(APPLE_BODY_PATH);
      c.stroke(APPLE_LEAF_PATH);
      c.restore();
    };
    drawChromatic(lx * warpPx + 4, ly * warpPx + 3, palette.rgbWarm);
    drawChromatic(-lx * warpPx - 3, -ly * warpPx - 2, palette.rgbCool);

    // 4. Translucent Theme-Harmonized Smoked Glass Core + Soft Inward Rim Light Bleed
    const renderClippedPart = (path) => {
      c.save();
      c.clip(path);
      const coreGrad = c.createLinearGradient(0, 0, 0, 1000);
      coreGrad.addColorStop(0, palette.coreFillTop);
      coreGrad.addColorStop(1, palette.coreFillBottom);
      c.fillStyle = coreGrad;
      c.fillRect(-100, -100, 1020, 1200);

      // Soft inner light gradient bleeding inward from the lit rim (gives 3D sculpted glass volume)
      const innerGrad = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
      innerGrad.addColorStop(0, `rgba(${palette.rimRgb}, ${0.18 * arcTightness})`);
      innerGrad.addColorStop(0.24, "rgba(0, 0, 0, 0)");
      innerGrad.addColorStop(0.68, "rgba(0, 0, 0, 0)");
      innerGrad.addColorStop(0.92, `rgba(${palette.rimRgb}, ${0.28 * arcTightness})`);
      innerGrad.addColorStop(1, `rgba(255, 255, 255, ${0.48 * arcTightness})`);
      c.fillStyle = innerGrad;
      c.fillRect(-100, -100, 1020, 1200);

      // Secondary luminous rim glow specifically hugging the iconic Apple bite curve
      const biteGlow = c.createRadialGradient(690, 520, 10, 690, 520, 220);
      const biteStrength = (0.3 + 0.24 * Math.sin(p * Math.PI * 1.4)) * vis;
      biteGlow.addColorStop(0, `rgba(255, 255, 255, ${biteStrength})`);
      biteGlow.addColorStop(0.5, `rgba(${palette.rimRgb}, ${biteStrength * 0.32})`);
      biteGlow.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = biteGlow;
      c.fillRect(-100, -100, 1020, 1200);
      c.restore();
    };
    renderClippedPart(APPLE_BODY_PATH);
    renderClippedPart(APPLE_LEAF_PATH);

    // 5. Razor-crisp Specular Luminous Edge Stroke
    c.save();
    c.strokeStyle = makeRimGrad(0.98, 0.45, 0.28);
    c.lineWidth = isMini ? 22 : 14;
    c.lineJoin = "round";
    c.shadowColor = palette.coreTint;
    c.shadowBlur = isMini ? 4 : 14;
    c.stroke(APPLE_BODY_PATH);
    c.stroke(APPLE_LEAF_PATH);
    c.restore();

    // Subtle warm amber chromatic spark on emergence/fade (seen in Frame 1 of Backdrop video)
    const edgeSpark = Math.sin(p * Math.PI) < 0.48 ? (1 - Math.sin(p * Math.PI) / 0.48) : 0;
    if (edgeSpark > 0.02) {
      c.save();
      c.globalCompositeOperation = "lighter";
      const spGrad = c.createRadialGradient(255, 955, 0, 255, 955, 165);
      spGrad.addColorStop(0, palette.ember);
      spGrad.addColorStop(0.45, palette.rgbWarm);
      spGrad.addColorStop(1, "rgba(255, 120, 50, 0)");
      c.globalAlpha = edgeSpark * 0.85;
      c.fillStyle = spGrad;
      c.beginPath();
      c.arc(255, 955, 165, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }

    c.restore(); // end SVG space
    c.restore(); // end center translate
  }

  // ---- ACT 2 RENDERER: ORBITAL-LIT FINDER FACE WITH SPLIT-CHIN DIVIDER ----
  function traceFinderUpperNose(c, R) {
    c.beginPath();
    c.moveTo(0.125 * R, -0.62 * R);
    c.bezierCurveTo(-0.025 * R, -0.35 * R, -0.105 * R, -0.09 * R, -0.08 * R, 0.1 * R);
    c.quadraticCurveTo(-0.075 * R, 0.16 * R, -0.015 * R, 0.165 * R);
    c.lineTo(0.135 * R, 0.165 * R);
    c.quadraticCurveTo(0.165 * R, 0.165 * R, 0.165 * R, 0.2 * R);
    c.lineTo(0.165 * R, 0.415 * R);
  }

  // Lower chin continuation seen in Backdrop Frames 11–15 (runs cleanly through smile toward chin)
  function traceFinderChinLine(c, R) {
    c.beginPath();
    c.moveTo(0.165 * R, 0.405 * R);
    c.quadraticCurveTo(0.175 * R, 0.62 * R, 0.215 * R, 0.84 * R);
  }

  function traceFinderSmile(c, R) {
    c.beginPath();
    c.moveTo(-0.43 * R, 0.285 * R);
    c.bezierCurveTo(-0.22 * R, 0.61 * R, 0.22 * R, 0.61 * R, 0.43 * R, 0.285 * R);
  }

  function drawFinderEye(c, ex, ey, R, lightSide, intensity, palette) {
    // lightSide sweeps smoothly from +1 (right-edge lit, Frames 10-11) to -1 (left-edge lit, Frames 13-15)
    const ew = 0.135 * R;
    const eh = 0.195 * R;
    const dir = lightSide >= 0 ? 1 : -1;
    const edgeX = ex + dir * ew * 0.34;
    const tailX = ex - dir * ew * 0.92;

    c.save();
    const grad = c.createLinearGradient(tailX, ey, edgeX + dir * 0.02 * R, ey);
    grad.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
    grad.addColorStop(0.44, `rgba(${palette.rimRgb}, ${0.09 * intensity})`);
    grad.addColorStop(0.8, `rgba(${palette.rimRgb}, ${0.5 * intensity})`);
    grad.addColorStop(1, `rgba(255, 255, 255, ${0.95 * intensity})`);

    c.beginPath();
    if (dir > 0) {
      c.ellipse(ex - ew * 0.04, ey, ew * 0.46, eh * 0.5, 0, Math.PI * 0.5, Math.PI * 1.5);
      c.lineTo(edgeX, ey - eh * 0.45);
      c.quadraticCurveTo(edgeX + 0.018 * R, ey - eh * 0.45, edgeX + 0.018 * R, ey - eh * 0.34);
      c.lineTo(edgeX + 0.018 * R, ey + eh * 0.34);
      c.quadraticCurveTo(edgeX + 0.018 * R, ey + eh * 0.45, edgeX, ey + eh * 0.45);
    } else {
      c.ellipse(ex + ew * 0.04, ey, ew * 0.46, eh * 0.5, 0, -Math.PI * 0.5, Math.PI * 0.5);
      c.lineTo(edgeX, ey + eh * 0.45);
      c.quadraticCurveTo(edgeX - 0.018 * R, ey + eh * 0.45, edgeX - 0.018 * R, ey + eh * 0.34);
      c.lineTo(edgeX - 0.018 * R, ey - eh * 0.34);
      c.quadraticCurveTo(edgeX - 0.018 * R, ey - eh * 0.45, edgeX, ey - eh * 0.45);
    }
    c.closePath();
    c.fillStyle = grad;
    c.fill();

    // Crisp luminous vertical specular rim on the lit side of the eye
    c.beginPath();
    c.moveTo(edgeX + dir * 0.01 * R, ey - eh * 0.42);
    c.lineTo(edgeX + dir * 0.01 * R, ey + eh * 0.42);
    c.lineCap = "round";
    c.lineWidth = Math.max(1.1, 0.025 * R);
    c.strokeStyle = `rgba(255, 255, 255, ${Math.min(1, 0.92 * intensity)})`;
    c.shadowColor = `rgba(${palette.rimRgb}, 0.88)`;
    c.shadowBlur = 0.13 * R;
    c.stroke();
    c.restore();
  }

  function drawEclipseFinder(c, cx, cy, R, p, vis, palette, isMini) {
    if (vis <= 0.005) return;

    // Light sweeps smoothly from right (+1) to left (-1) across Act 2 (Frames 10 → 16)
    const lightSide = Math.cos(p * Math.PI);
    const chinReveal = smoothstep(0.08, 0.34, p) * smoothstep(1.0, 0.8, p);
    const intensity = vis * (0.94 + 0.06 * Math.sin(p * Math.PI * 2));

    c.save();
    c.translate(cx, cy);
    c.globalAlpha = vis;

    // 1. Subtle atmospheric aura
    if (!isMini) {
      const auraR = R * 1.48;
      const auraGrad = c.createRadialGradient(
        lightSide * 0.12 * R,
        0.08 * R,
        0.06 * R,
        0,
        0.08 * R,
        auraR
      );
      auraGrad.addColorStop(0, palette.aura);
      auraGrad.addColorStop(0.5, "rgba(255, 255, 255, 0.03)");
      auraGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = auraGrad;
      c.beginPath();
      c.arc(0, 0.08 * R, auraR, 0, Math.PI * 2);
      c.fill();
    }

    // 2. RGB Timewarp Chromatic Dispersion Passes
    const warp = (isMini ? 0.018 : 0.022) * R;
    const drawFinderChromatic = (dx, dy, color) => {
      c.save();
      c.translate(dx, dy);
      c.globalCompositeOperation = "lighter";
      c.strokeStyle = color;
      c.lineCap = "round";
      c.lineJoin = "round";
      c.shadowColor = color;
      c.shadowBlur = 0.14 * R;

      traceFinderUpperNose(c, R);
      c.lineWidth = Math.max(1.0, 0.028 * R);
      c.stroke();

      traceFinderSmile(c, R);
      c.lineWidth = Math.max(1.0, 0.024 * R);
      c.stroke();

      if (chinReveal > 0.04) {
        c.globalAlpha = chinReveal * 0.6;
        traceFinderChinLine(c, R);
        c.lineWidth = Math.max(0.9, 0.02 * R);
        c.stroke();
      }
      c.restore();
    };
    drawFinderChromatic(lightSide * warp + 0.01 * R, 0.008 * R, palette.rgbWarm);
    drawFinderChromatic(-lightSide * warp - 0.01 * R, -0.006 * R, palette.rgbCool);

    // 3. Sculpted Eyes (lit edge flips smoothly right -> left across Act 2)
    drawFinderEye(c, -0.34 * R, -0.09 * R, R, lightSide, intensity, palette);
    drawFinderEye(c, 0.34 * R, -0.09 * R, R, lightSide, intensity, palette);

    // 4. Sculpted 3D Nose Bevel Volume
    c.save();
    c.beginPath();
    c.moveTo(0.125 * R, -0.62 * R);
    c.bezierCurveTo(-0.025 * R, -0.35 * R, -0.105 * R, -0.09 * R, -0.08 * R, 0.1 * R);
    c.quadraticCurveTo(-0.075 * R, 0.16 * R, -0.015 * R, 0.165 * R);
    c.lineTo(0.135 * R, 0.165 * R);
    c.quadraticCurveTo(0.165 * R, 0.165 * R, 0.165 * R, 0.2 * R);
    c.lineTo(0.165 * R, 0.415 * R);
    c.lineTo(-0.16 * R, 0.415 * R);
    c.bezierCurveTo(-0.24 * R, 0.12 * R, -0.19 * R, -0.28 * R, 0.125 * R, -0.62 * R);
    c.closePath();
    const bevelGrad = c.createLinearGradient(-0.22 * R, -0.04 * R, 0.18 * R, 0.1 * R);
    bevelGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
    bevelGrad.addColorStop(0.58, `rgba(${palette.rimRgb}, ${0.12 * intensity})`);
    bevelGrad.addColorStop(0.86, `rgba(${palette.rimRgb}, ${0.28 * intensity})`);
    bevelGrad.addColorStop(1, `rgba(255, 255, 255, ${0.42 * intensity})`);
    c.fillStyle = bevelGrad;
    c.fill();
    c.restore();

    // 5. Crisp Luminous Nose Rim + Traveling Highlight
    c.save();
    const noseGrad = c.createLinearGradient(0, -0.62 * R, 0, 0.44 * R);
    const peakStop = clamp01(0.28 + 0.46 * p);
    noseGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0.06)`);
    noseGrad.addColorStop(Math.max(0.04, peakStop - 0.24), `rgba(${palette.rimRgb}, ${0.68 * intensity})`);
    noseGrad.addColorStop(peakStop, palette.coreTint);
    noseGrad.addColorStop(Math.min(0.96, peakStop + 0.24), `rgba(255, 255, 255, ${0.88 * intensity})`);
    noseGrad.addColorStop(1, `rgba(${palette.rimRgb}, ${0.92 * intensity})`);

    traceFinderUpperNose(c, R);
    c.lineCap = "round";
    c.lineJoin = "round";
    c.lineWidth = Math.max(1.4, 0.042 * R);
    c.strokeStyle = `rgba(${palette.rimRgb}, ${0.28 * intensity})`;
    c.shadowColor = `rgba(${palette.rimRgb}, 0.85)`;
    c.shadowBlur = 0.2 * R;
    c.stroke();

    traceFinderUpperNose(c, R);
    c.lineWidth = Math.max(1.1, 0.023 * R);
    c.strokeStyle = noseGrad;
    c.shadowColor = palette.coreTint;
    c.shadowBlur = 0.09 * R;
    c.stroke();

    // Lower split-chin continuation (Backdrop Frames 11–15)
    if (chinReveal > 0.01) {
      const chinGrad = c.createLinearGradient(0.165 * R, 0.4 * R, 0.215 * R, 0.84 * R);
      chinGrad.addColorStop(0, `rgba(255, 255, 255, ${0.72 * chinReveal * intensity})`);
      chinGrad.addColorStop(0.55, `rgba(${palette.rimRgb}, ${0.46 * chinReveal * intensity})`);
      chinGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);

      traceFinderChinLine(c, R);
      c.lineCap = "round";
      c.lineWidth = Math.max(1.0, 0.02 * R);
      c.strokeStyle = chinGrad;
      c.shadowColor = `rgba(${palette.rimRgb}, 0.76)`;
      c.shadowBlur = 0.12 * R;
      c.stroke();
    }

    // Signature warm amber ember at the bottom-right nose step (brightest on Frame 10 emergence)
    const emberBoost = 0.65 + 0.55 * (1 - smoothstep(0.05, 0.55, p));
    const emberR = 0.13 * R * emberBoost;
    const emberGrad = c.createRadialGradient(0.165 * R, 0.405 * R, 0, 0.165 * R, 0.405 * R, emberR);
    emberGrad.addColorStop(0, palette.ember);
    emberGrad.addColorStop(0.45, palette.rgbWarm);
    emberGrad.addColorStop(1, "rgba(255, 140, 60, 0)");
    c.globalCompositeOperation = "lighter";
    c.fillStyle = emberGrad;
    c.beginPath();
    c.arc(0.165 * R, 0.405 * R, emberR, 0, Math.PI * 2);
    c.fill();
    c.restore();

    // 6. Sculpted Crescent Smile + Soft Downward Volumetric Glow Veil
    c.save();
    c.beginPath();
    c.moveTo(-0.43 * R, 0.285 * R);
    c.bezierCurveTo(-0.22 * R, 0.61 * R, 0.22 * R, 0.61 * R, 0.43 * R, 0.285 * R);
    c.bezierCurveTo(0.22 * R, 0.73 * R, -0.22 * R, 0.73 * R, -0.43 * R, 0.285 * R);
    c.closePath();
    const smileVeil = c.createLinearGradient(0, 0.36 * R, 0, 0.72 * R);
    smileVeil.addColorStop(0, `rgba(${palette.rimRgb}, ${0.26 * intensity})`);
    smileVeil.addColorStop(0.5, `rgba(${palette.rimRgb}, ${0.1 * intensity})`);
    smileVeil.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);
    c.fillStyle = smileVeil;
    c.fill();

    const smileStroke = c.createLinearGradient(-0.44 * R, 0.46 * R, 0.44 * R, 0.46 * R);
    const smilePeak = clamp01(0.5 + 0.18 * lightSide);
    smileStroke.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
    smileStroke.addColorStop(0.2, `rgba(${palette.rimRgb}, ${0.58 * intensity})`);
    smileStroke.addColorStop(smilePeak, palette.coreTint);
    smileStroke.addColorStop(0.8, `rgba(${palette.rimRgb}, ${0.58 * intensity})`);
    smileStroke.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);

    traceFinderSmile(c, R);
    c.lineCap = "round";
    c.lineWidth = Math.max(1.1, 0.024 * R);
    c.strokeStyle = smileStroke;
    c.shadowColor = `rgba(${palette.rimRgb}, 0.9)`;
    c.shadowBlur = 0.16 * R;
    c.stroke();
    c.restore();

    c.restore();
  }

  // Unified 13.2s Backdrop Timeline Renderer (Apple Logo ↔ Finder Face)
  function drawBackdropSequence(c, cx, cy, R, timeSec, palette, isMini = false) {
    const tCycle = ((timeSec % CYCLE_DURATION) + CYCLE_DURATION) % CYCLE_DURATION;

    if (tCycle < 6.2) {
      // Act 1: Bitten Apple Logo
      const p = tCycle / 6.2;
      const vis = smoothstep(0.0, 0.17, p) * smoothstep(1.0, 0.81, p);
      drawEclipseApple(c, cx, cy, R, p, vis, palette, isMini);
      return "Apple Logo";
    }
    if (tCycle >= 6.7 && tCycle < 12.7) {
      // Act 2: Sculpted Finder Face
      const p = (tCycle - 6.7) / 6.0;
      const vis = smoothstep(0.0, 0.16, p) * smoothstep(1.0, 0.82, p);
      drawEclipseFinder(c, cx, cy, R, p, vis, palette, isMini);
      return "Finder";
    }
    return tCycle < 6.7 ? "Apple Logo" : "Finder";
  }

  function frame(now) {
    const dt = Math.min(0.05, Math.max(0, (now - lastTs) / 1000));
    lastTs = now;

    if (!document.hidden) {
      if (!motionPaused) {
        simTime += dt;
      }

      // Smooth damped pointer parallax
      mouseX += (targetMouseX - mouseX) * 0.06;
      mouseY += (targetMouseY - mouseY) * 0.06;

      const palette = getMacThemeMeta(currentTheme);
      let activePhase = "Apple Logo";

      // 1. Render Borderless Sidebar Dynamic Logo (directly above Settings)
      if (sidebarCtx && sidebarCanvas) {
        sidebarCtx.save();
        sidebarCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        sidebarCtx.clearRect(0, 0, sbW, sbH);
        const sbR = Math.min(sbW, sbH) * 0.38;
        drawBackdropSequence(
          sidebarCtx,
          sbW * 0.5 + mouseX * 3.5,
          sbH * 0.5 + mouseY * 2.5,
          sbR,
          simTime,
          palette,
          false
        );
        sidebarCtx.restore();
      }

      // 2. Render Synchronized Miniature Logo inside the Floating Liquid Glass Dock
      if (miniCtx && miniCanvas) {
        miniCtx.clearRect(0, 0, miniCanvas.width, miniCanvas.height);
        drawBackdropSequence(
          miniCtx,
          miniCanvas.width * 0.5,
          miniCanvas.height * 0.51,
          miniCanvas.height * 0.36,
          simTime,
          palette,
          true
        );
      }

      // 3. Render Full-Screen Center-Stage Canvas during Backdrop Showcase Mode
      if (showcaseActive && showcaseCtx && showcaseCanvas) {
        showcaseCtx.save();
        showcaseCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        showcaseCtx.clearRect(0, 0, width, height);
        const bigR = Math.min(width, height) * 0.245;
        drawBackdropSequence(
          showcaseCtx,
          width * 0.5 + mouseX * 14,
          height * 0.46 + mouseY * 10,
          bigR,
          simTime,
          palette,
          false
        );
        showcaseCtx.restore();
      }
    }

    requestAnimationFrame(frame);
  }

  requestAnimationFrame(frame);
}

async function initPlatformChrome() {
  // Fast browser/macOS detection so macOS glass renders without flicker
  const uaMac = /Mac/i.test(navigator.platform || navigator.userAgent || "");

  if (!invoke) {
    if (uaMac) initMacExperience();
    return;
  }

  try {
    const info = await invoke("get_platform_info");
    if (info?.os === "macos") {
      initMacExperience();
      return;
    }
    if (!info || !info.custom_titlebar) return;

    document.body.classList.add("platform-linux");

    document.getElementById("btn-win-min")?.addEventListener("click", () => {
      invoke("window_minimize").catch(() => {});
    });

    document.getElementById("btn-win-max")?.addEventListener("click", async () => {
      try {
        const maximized = await invoke("window_toggle_maximize");
        updateMaximizeIcon(maximized);
      } catch {
        // ignore
      }
    });

    document.getElementById("btn-win-close")?.addEventListener("click", () => {
      invoke("window_close").catch(() => {});
    });

    const syncMaximizeState = () => {
      const win = window.__TAURI__?.window?.getCurrentWindow?.();
      if (win?.isMaximized) {
        win.isMaximized().then(updateMaximizeIcon).catch(() => {});
      }
    };
    window.addEventListener("resize", syncMaximizeState);
    syncMaximizeState();

    const RESIZE_DIR_MAP = {
      n: "North",
      s: "South",
      e: "East",
      w: "West",
      ne: "NorthEast",
      nw: "NorthWest",
      se: "SouthEast",
      sw: "SouthWest",
    };

    document.querySelectorAll(".linux-resize-handle").forEach((handle) => {
      handle.addEventListener("mousedown", (e) => {
        if (e.button !== 0) return;
        const direction = RESIZE_DIR_MAP[handle.dataset.resizeDir];
        const win = window.__TAURI__?.window?.getCurrentWindow?.();
        if (direction && win?.startResizeDragging) {
          e.preventDefault();
          win.startResizeDragging(direction).catch(() => {});
        }
      });
    });
  } catch {
    if (uaMac) initMacExperience();
  }
}

// Boot
initPlatformChrome();
loadSettings();
refreshOverview(false);
setInterval(() => refreshOverview(false), 5000);
