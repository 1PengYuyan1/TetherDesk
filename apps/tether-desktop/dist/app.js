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
    "mesh.optPin": "6 位 PIN 加密",
    "mesh.optNoTun": "零代理冲突模式（推荐）",
    "mesh.inviteReady": "邀请码已生成",
    "mesh.copyToken": "复制邀请码",
    "mesh.copyCmd": "复制终端命令",
    "mesh.waitingPeers": "本机已就绪，等待其他设备加入",
    "mesh.openDesktop": "远程桌面",
    "mesh.openSsh": "打开终端",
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
    "mesh.optPin": "6-digit PIN encryption",
    "mesh.optNoTun": "Zero-proxy-conflict mode (recommended)",
    "mesh.inviteReady": "Invite Code Ready",
    "mesh.copyToken": "Copy Code",
    "mesh.copyCmd": "Copy CLI Command",
    "mesh.waitingPeers": "Ready — waiting for other devices to join",
    "mesh.openDesktop": "Remote Desktop",
    "mesh.openSsh": "Terminal SSH",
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
let currentSettings = null;
let latestOverview = null;
let latestUpdateInfo = null;
let currentInvite = { token: "", command: "", pin: null };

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

function renderOverview(data) {
  const running = Boolean(data.node && data.node.running);
  document.getElementById("mesh-status-dot").classList.toggle("online", running);
  document.getElementById("sidebar-status-text").textContent = running
    ? t("status.onlineN", { n: data.node.peer_count || 0 })
    : t("status.offline");

  document.getElementById("mesh-onboarding").classList.toggle("hidden", running);
  document.getElementById("mesh-connected-area").classList.toggle("hidden", !running);
  document.getElementById("btn-invite-more").classList.toggle("hidden", !running);
  document.getElementById("btn-refresh-mesh").classList.toggle("hidden", !running);
  document.getElementById("btn-stop-mesh").classList.toggle("hidden", !running);

  if (running) {
    document.getElementById("connected-net-info").textContent =
      `${data.network_name || "-"} · ${data.hostname}`;

    const container = document.getElementById("devices-cards");
    const remotes = (data.devices || []).filter((d) => !d.is_local);

    if (remotes.length === 0) {
      container.innerHTML = `<div class="card empty" style="grid-column: 1 / -1;">${escapeHtml(t("mesh.waitingPeers"))}</div>`;
    } else {
      container.innerHTML = remotes
        .map((d) => {
          const linkBadge = d.is_p2p
            ? `<span class="badge pass">${t("mesh.p2p")} · ${escapeHtml(d.rtt_ms)} ms</span>`
            : `<span class="badge warn">${t("mesh.relay")} · ${escapeHtml(d.rtt_ms)} ms</span>`;
          const rdTarget = d.rustdesk_target || d.ipv4;
          const rdState = d.rustdesk_21118 ? t("mesh.rdOk") : t("mesh.rdOff");
          const sshState = d.ssh_22 ? t("mesh.sshOk") : t("mesh.sshOff");
          return `
            <div class="device-card">
              <div class="device-top">
                <div class="device-name">${escapeHtml(d.hostname)}</div>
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
              </div>
            </div>`;
        })
        .join("");
    }
  }

  renderAssistPanel(data.assist);
}

function showInviteBanner(token, command, pin) {
  currentInvite = { token, command, pin };
  const banner = document.getElementById("invite-banner");
  const pinEl = document.getElementById("invite-pin-line");
  document.getElementById("invite-code-text").textContent = token;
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
    const res = await invoke("init_mesh", {
      req: {
        name: document.getElementById("init-name").value.trim() || null,
        subnet: null,
        fixed_ip: document.getElementById("init-ip").value.trim() || null,
        use_pin: document.getElementById("init-pin").checked,
        no_tun: document.getElementById("init-notun").checked,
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
    panel.innerHTML = `
      <div class="card-header">
        <h3>${t("assist.readyHost")}</h3>
        ${connBadge}
      </div>
      ${assist.pin ? `<div class="pin-banner">PIN: <strong>${escapeHtml(assist.pin)}</strong></div>` : ""}
      <pre class="code-block">${escapeHtml(assist.token || "")}</pre>
      <div class="actions">
        <button class="btn primary" onclick="openDevice('${escapeHtml(assist.local_forward)}', false)">${t("mesh.openDesktop")}</button>
        <button class="btn secondary" id="btn-copy-assist-tok">${t("assist.copyToken")}</button>
        <button class="btn secondary" id="btn-copy-assist-cmd">${t("assist.copyCmd")}</button>
      </div>
      <details class="advanced">
        <summary>${t("assist.scriptsSummary")}</summary>
        <div class="actions" style="margin-top: 10px;">
          <button class="btn secondary small-btn" id="btn-copy-assist-mac">macOS (.command)</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-linux">Linux (.sh)</button>
        </div>
      </details>
    `;
    document.getElementById("btn-copy-assist-tok").onclick = () => copyText(assist.token || "");
    document.getElementById("btn-copy-assist-cmd").onclick = () => copyText(assist.join_command || "");
    document.getElementById("btn-copy-assist-mac").onclick = () => copyText(assist.macos_script || "");
    document.getElementById("btn-copy-assist-linux").onclick = () => copyText(assist.linux_script || "");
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
    const snap = await invoke("start_assist_host", { port, usePin });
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

// ===== SETTINGS, LANGUAGE, AUTOSTART & GITHUB RELEASES UPDATER =====
async function loadSettings() {
  if (!invoke) return;
  try {
    const s = await invoke("get_settings");
    currentSettings = s;
    currentLang = s.language === "en" ? "en" : "zh";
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
        req: { language: lang, auto_update: null, autostart: null },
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
      req: { language: null, auto_update: null, autostart: checked },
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
      req: { language: null, auto_update: checked, autostart: null },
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

// ===== LINUX FRAMELESS WINDOW CHROME =====
function updateMaximizeIcon(isMaximized) {
  document.body.classList.toggle("window-maximized", Boolean(isMaximized));
  document.getElementById("icon-win-max")?.classList.toggle("hidden", Boolean(isMaximized));
  document.getElementById("icon-win-restore")?.classList.toggle("hidden", !isMaximized);
}

async function initPlatformChrome() {
  if (!invoke) return;
  try {
    const info = await invoke("get_platform_info");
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
    // Non-Tauri browser preview
  }
}

// Boot
initPlatformChrome();
loadSettings();
refreshOverview(false);
setInterval(() => refreshOverview(false), 5000);
