const invoke = window.__TAURI__?.core?.invoke;

function showToast(msg, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.borderColor = isError ? "rgba(251,113,133,0.65)" : "rgba(56,189,248,0.55)";
  el.classList.remove("hidden");
  clearTimeout(showToast._timer);
  showToast._timer = setTimeout(() => el.classList.add("hidden"), 3800);
}

async function copyText(text, label = "已复制到剪贴板") {
  try {
    await navigator.clipboard.writeText(text);
    showToast(label);
  } catch {
    showToast("复制失败，请手动选中复制", true);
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

let currentInvite = { token: "", command: "", pin: null };

async function refreshOverview(syncSsh = false) {
  if (!invoke) return;
  try {
    const data = await invoke("get_overview", { syncSsh });
    renderOverview(data);
  } catch (err) {
    showToast(`获取状态失败: ${err}`, true);
  }
}

function renderOverview(data) {
  const running = Boolean(data.node && data.node.running);
  document.getElementById("mesh-status-dot").classList.toggle("online", running);
  document.getElementById("sidebar-status-text").textContent = running
    ? `已在线 · ${data.node.peer_count || 0} 台远端`
    : "未连接";

  document.getElementById("mesh-onboarding").classList.toggle("hidden", running);
  document.getElementById("mesh-connected-area").classList.toggle("hidden", !running);
  document.getElementById("btn-invite-more").classList.toggle("hidden", !running);
  document.getElementById("btn-refresh-mesh").classList.toggle("hidden", !running);
  document.getElementById("btn-stop-mesh").classList.toggle("hidden", !running);

  if (running) {
    const modeLabel = data.node.no_tun ? "零代理冲突模式" : "虚拟网卡模式";
    document.getElementById("connected-net-info").textContent =
      `网络 ${data.network_name || "-"} · 本机 ${data.hostname} · ${modeLabel}`;

    const container = document.getElementById("devices-cards");
    const remotes = (data.devices || []).filter((d) => !d.is_local);

    if (remotes.length === 0) {
      container.innerHTML = `
        <div class="card empty" style="grid-column: 1 / -1;">
          <div><strong>本机已就绪，正在等待你的其他电脑加入…</strong></div>
          <div class="muted small">点击右上角「+ 邀请新电脑加入」复制邀请码，在另一台电脑粘贴即可自动出现。</div>
        </div>`;
    } else {
      container.innerHTML = remotes
        .map((d) => {
          const linkBadge = d.is_p2p
            ? `<span class="badge pass">🟢 直连 · ${escapeHtml(d.rtt_ms)} ms</span>`
            : `<span class="badge warn">🟡 中转 · ${escapeHtml(d.rtt_ms)} ms</span>`;
          const rdTarget = d.rustdesk_target || d.ipv4;
          const rdState = d.rustdesk_21118 ? "远程桌面可用" : "未检测到 RustDesk";
          const sshState = d.ssh_22 ? "SSH 可用" : "SSH 未开";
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
                <button class="btn primary" onclick="openDevice('${escapeHtml(rdTarget)}', false)">打开远程桌面</button>
                <button class="btn secondary" onclick="openDevice('${escapeHtml(d.ssh_alias)}', true)">打开终端 SSH</button>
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
    pinEl.innerHTML = `6 位数字密码：<strong>${escapeHtml(pin)}</strong>（请单独发给另一台电脑）`;
  } else {
    pinEl.classList.add("hidden");
  }
  banner.classList.remove("hidden");
}

document.getElementById("btn-close-invite").onclick = () => {
  document.getElementById("invite-banner").classList.add("hidden");
};
document.getElementById("btn-copy-invite-token").onclick = () =>
  copyText(currentInvite.token, "已复制邀请码，去另一台电脑粘贴即可");
document.getElementById("btn-copy-invite-cmd").onclick = () =>
  copyText(currentInvite.command, "已复制终端一键加入命令");

document.getElementById("btn-invite-more").onclick = async () => {
  try {
    const res = await invoke("export_pack", { usePin: false });
    const match = res.command.match(/'([^']+)'/);
    const tok = match ? match[1] : res.command;
    showInviteBanner(tok, res.command, res.pin);
  } catch (err) {
    showToast(`生成邀请码失败: ${err}`, true);
  }
};

window.openDevice = async (target, viaSsh) => {
  try {
    await invoke("open_device", { target, viaSsh });
    showToast(viaSsh ? "已打开 SSH 终端" : "正在启动 RustDesk 远程桌面…");
  } catch (err) {
    showToast(`打开失败: ${err}`, true);
  }
};

document.getElementById("btn-refresh-mesh").onclick = async () => {
  await refreshOverview(true);
  showToast("已刷新设备列表");
};

document.getElementById("btn-stop-mesh").onclick = async () => {
  try {
    await invoke("stop_mesh");
    document.getElementById("invite-banner").classList.add("hidden");
    showToast("已断开 TetherDesk 连接");
    await refreshOverview(false);
  } catch (err) {
    showToast(`断开失败: ${err}`, true);
  }
};

// One-click Create Network
document.getElementById("btn-init-mesh").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = "正在自动选节点并创建…";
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
    showToast("创建成功！复制上方邀请码去另一台电脑粘贴即可");
    await refreshOverview(false);
  } catch (err) {
    showToast(`创建失败: ${err}`, true);
  } finally {
    btn.disabled = false;
    btn.textContent = "一键创建我的网络";
  }
};

// Auto-inspect pasted join token to reveal PIN / SSH key confirmation only when needed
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
          <div><strong>检测到对方附带了 SSH 公钥</strong>（允许对方免密 SSH 登录本机）</div>
          <div class="mono muted">${escapeHtml(p.ssh_key_fingerprint)}</div>
          <label class="checkbox">
            <input type="checkbox" id="accept-ssh-key-cb" /> 允许对方免密 SSH 登录本机（不勾选也可正常远程桌面）
          </label>`;
      } else {
        sshBox.classList.add("hidden");
      }
    }
  } catch {
    // Wait until user finishes pasting or enters valid PIN
  }
}

document.getElementById("join-token").addEventListener("input", checkJoinTokenInput);
document.getElementById("join-pin").addEventListener("input", checkJoinTokenInput);

document.getElementById("btn-join-mesh").onclick = async (e) => {
  const token = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  if (!token) return showToast("请先粘贴另一台电脑的邀请码", true);

  const acceptCb = document.getElementById("accept-ssh-key-cb");
  const acceptSshKey = Boolean(acceptCb && acceptCb.checked);

  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = "正在加入网络…";
  try {
    await invoke("join_mesh", {
      req: {
        token,
        pin,
        fixed_ip: document.getElementById("join-ip").value.trim() || null,
        no_tun: document.getElementById("join-notun").checked,
        accept_ssh_key: acceptSshKey,
      },
    });
    document.getElementById("join-token").value = "";
    document.getElementById("join-pin").value = "";
    showToast("已成功加入网络！");
    await refreshOverview(true);
  } catch (err) {
    if (String(err).includes("PIN")) {
      document.getElementById("join-pin-wrap").classList.remove("hidden");
      showToast("该邀请码需要输入 6 位数字密码", true);
    } else {
      showToast(`加入失败: ${err}`, true);
    }
  } finally {
    btn.disabled = false;
    btn.textContent = "一键加入网络";
  }
};

// ===== VIEW 2: TEMP ASSIST =====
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
      ? `<span class="badge pass">🟢 对方已连上！现在可以直接打开远程桌面</span>`
      : `<span class="badge warn">🟡 等待对方输入协助口令…</span>`;
    panel.innerHTML = `
      <div class="card-header">
        <h3>临时协助已就绪</h3>
        ${connBadge}
      </div>
      <div class="step-list">
        <div class="step-row"><span class="step-num">1</span><span>复制下面的<strong>协助口令</strong>发给对方，让对方在 TetherDesk 的「临时帮人 → 接受临时协助」中粘贴。</span></div>
        <div class="step-row"><span class="step-num">2</span><span>等右上角变为「对方已连上」后，点击下方蓝色按钮打开远程桌面。</span></div>
      </div>
      ${assist.pin ? `<div class="pin-banner">6 位数字密码：<strong>${escapeHtml(assist.pin)}</strong>（请一并告知对方）</div>` : ""}
      <pre class="code-block">${escapeHtml(assist.token || "")}</pre>
      <div class="actions">
        <button class="btn primary" onclick="openDevice('${escapeHtml(assist.local_forward)}', false)">打开远程桌面</button>
        <button class="btn secondary" id="btn-copy-assist-tok">复制协助口令</button>
        <button class="btn secondary" id="btn-copy-assist-cmd">复制终端命令（对方没装桌面版用）</button>
      </div>
      <details class="advanced">
        <summary>对方没装 TetherDesk？复制一键脚本发给他双击</summary>
        <div class="actions" style="margin-top: 10px;">
          <button class="btn secondary small-btn" id="btn-copy-assist-mac">复制 macOS 脚本</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-linux">复制 Linux 脚本</button>
        </div>
      </details>
    `;
    document.getElementById("btn-copy-assist-tok").onclick = () =>
      copyText(assist.token || "", "已复制协助口令，发给对方即可");
    document.getElementById("btn-copy-assist-cmd").onclick = () =>
      copyText(assist.join_command || "", "已复制终端命令");
    document.getElementById("btn-copy-assist-mac").onclick = () =>
      copyText(assist.macos_script || "", "已复制 macOS 双击脚本");
    document.getElementById("btn-copy-assist-linux").onclick = () =>
      copyText(assist.linux_script || "", "已复制 Linux 脚本");
  } else {
    panel.innerHTML = `
      <div class="card-header">
        <h3>正在接受远程协助</h3>
        <span class="badge pass">🟢 已连接加密通道</span>
      </div>
      <p class="muted">对方现在可以通过 RustDesk 看到并协助你的电脑。完成后点击右上角「结束本次协助」或直接退出软件，所有临时设置会自动还原。</p>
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
  btn.textContent = "正在准备临时通道…";
  try {
    const port = parseInt(document.getElementById("assist-port").value, 10) || 21128;
    const usePin = document.getElementById("assist-pin").checked;
    const snap = await invoke("start_assist_host", { port, usePin });
    renderAssistPanel(snap);
    showToast("协助口令已生成，复制发给对方即可");
  } catch (err) {
    showToast(`发起协助失败: ${err}`, true);
  } finally {
    btn.disabled = false;
    btn.textContent = "生成协助口令";
  }
};

document.getElementById("btn-assist-join").onclick = async (e) => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const pin = document.getElementById("assist-join-pin").value.trim() || null;
  if (!tokenStr) return showToast("请先粘贴对方发来的协助口令", true);

  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = "正在连接…";
  try {
    const snap = await invoke("start_assist_join", { tokenStr, pin });
    renderAssistPanel(snap);
    showToast("已连上临时协助通道，随时可点击结束断开");
  } catch (err) {
    showToast(`加入协助失败: ${err}`, true);
  } finally {
    btn.disabled = false;
    btn.textContent = "接受临时协助";
  }
};

document.getElementById("btn-stop-assist").onclick = async () => {
  await invoke("stop_assist");
  renderAssistPanel(null);
  showToast("本次协助已结束，临时通道已彻底清理");
};

// ===== VIEW 3: DOCTOR =====
async function runDoctorUi() {
  const btn = document.getElementById("btn-run-doctor");
  btn.disabled = true;
  btn.textContent = "体检中…";
  try {
    const rep = await invoke("run_doctor");
    const list = document.getElementById("doctor-checks");
    list.innerHTML = rep.checks
      .map((c) => {
        const cls = c.severity === "pass" ? "pass" : c.severity === "warn" ? "warn" : "fail";
        const icon = c.severity === "pass" ? "🟢 正常" : c.severity === "warn" ? "🟡 提示" : "🔴 异常";
        return `<div class="check-item">
          <div class="check-top">
            <span class="badge ${cls}">${icon}</span>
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
            <button class="btn primary small-btn" onclick="applyFix('${escapeHtml(f.kind)}')">一键修复</button>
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
      document.getElementById("btn-copy-yaml").onclick = () =>
        copyText(rep.proxy_yaml_snippet, "已复制代理放行规则");
    } else {
      yamlCard.classList.add("hidden");
    }
  } catch (err) {
    showToast(`体检失败: ${err}`, true);
  } finally {
    btn.disabled = false;
    btn.textContent = "重新体检";
  }
}

window.applyFix = async (kind) => {
  try {
    const msg = await invoke("apply_doctor_fix", { kind });
    showToast(msg);
    await runDoctorUi();
  } catch (err) {
    showToast(`修复失败: ${err}`, true);
  }
};
document.getElementById("btn-run-doctor").onclick = runDoctorUi;

// ===== VIEW 4: PEERS =====
async function probePeersUi(apply) {
  const btn = apply
    ? document.getElementById("btn-apply-peers")
    : document.getElementById("btn-probe-peers");
  btn.disabled = true;
  try {
    const sel = await invoke("refresh_peers", { apply });
    const sum = document.getElementById("peers-summary");
    sum.classList.remove("hidden");
    sum.innerHTML = `<div><strong>当前自动选出的最佳握手节点：</strong><span class="mono" style="color:var(--mint)">${escapeHtml(sel.primary.join(" , "))}</span></div>`;

    const tbody = document.getElementById("peers-tbody");
    tbody.innerHTML = sel.probed
      .map((p) => {
        const badge = p.reachable
          ? `<span class="badge pass">🟢 可用</span>`
          : `<span class="badge fail">🔴 不可用</span>`;
        return `<tr>
          <td class="mono">${escapeHtml(p.uri)}</td>
          <td>${badge}</td>
          <td class="mono">${p.rtt_ms != null ? `${p.rtt_ms.toFixed(0)} ms` : "-"}</td>
          <td class="muted small">${p.reachable ? (p.fake_ip_bypassed ? "可用（已绕过代理干扰）" : "可用") : "已停服或超时"}</td>
        </tr>`;
      })
      .join("");
    showToast(apply ? "已切换为最优节点" : "测速完成");
  } catch (err) {
    showToast(`测速失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
}
document.getElementById("btn-probe-peers").onclick = () => probePeersUi(false);
document.getElementById("btn-apply-peers").onclick = () => probePeersUi(true);

refreshOverview(false);
setInterval(() => refreshOverview(false), 5000);
