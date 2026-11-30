const invoke = window.__TAURI__?.core?.invoke;

function showToast(msg, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.borderColor = isError ? "rgba(251,113,133,0.6)" : "rgba(56,189,248,0.5)";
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

// Navigation switching
document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`view-${btn.dataset.view}`).classList.add("active");
  });
});

let lastJoinPreview = null;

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
  const dot = document.getElementById("mesh-status-dot");
  dot.classList.toggle("online", data.node.running);
  document.getElementById("iso-mode-label").textContent =
    data.runtime_mode === "isolated" ? "Isolated 隔离模式" : "System 接管模式";
  document.getElementById("iso-rpc-label").textContent = `RPC ${data.rpc_portal}`;

  document.getElementById("stat-net").textContent = data.network_name || "未配置";
  document.getElementById("stat-ip").textContent = data.node.ipv4_addr
    ? data.node.ipv4_addr
    : data.subnet || "-";
  document.getElementById("stat-peers").textContent = String(data.node.peer_count || 0);
  document.getElementById("stat-ssh").textContent = data.ssh_synced
    ? "已同步 ~/.ssh/config"
    : "无损托管区块就绪";

  document.getElementById("mesh-subtitle").textContent = data.node.running
    ? `隔离实例运行中（PID ${data.node.pid ?? "外部托管"} · 本机 ${data.hostname}）`
    : "隔离实例未启动，不影响现有生产 EasyTier";

  document.getElementById("btn-stop-mesh").classList.toggle("hidden", !data.node.running);

  const tbody = document.getElementById("devices-tbody");
  if (!data.devices || data.devices.length === 0) {
    tbody.innerHTML = `<tr><td colspan="7" class="empty">当前隔离网格暂无在线设备。</td></tr>`;
  } else {
    tbody.innerHTML = data.devices
      .map((d) => {
        const linkBadge = d.is_local
          ? `<span class="badge local">Local</span>`
          : d.is_p2p
          ? `<span class="badge pass">🟢 ${escapeHtml(d.link)}</span>`
          : `<span class="badge warn">🟡 ${escapeHtml(d.link)}</span>`;
        const rd = d.rustdesk_21118
          ? `<span class="badge pass">✓ Open</span>`
          : `<span class="badge fail">✗ Closed</span>`;
        const ssh = d.ssh_22
          ? `<span class="badge pass">✓ Open</span>`
          : `<span class="muted">–</span>`;
        const rdTarget = d.rustdesk_target || d.ipv4;
        const ops = d.is_local
          ? `<span class="muted small">本机</span>`
          : `<div class="actions">
               <button class="btn primary small-btn" onclick="openDevice('${escapeHtml(rdTarget)}', false)">RustDesk</button>
               <button class="btn secondary small-btn" onclick="openDevice('${escapeHtml(d.ssh_alias)}', true)">SSH</button>
             </div>`;
        const ipSub = d.rustdesk_target && d.rustdesk_target !== d.ipv4
          ? `<div class="muted small mono">映射 ${escapeHtml(d.rustdesk_target)}</div>`
          : "";
        return `<tr>
          <td><strong>${escapeHtml(d.hostname)}</strong><div class="muted small mono">${escapeHtml(d.is_local ? "" : d.ssh_alias)}</div></td>
          <td class="mono">${escapeHtml(d.ipv4 || "-")}${ipSub}</td>
          <td>${linkBadge}</td>
          <td class="mono">${escapeHtml(d.rtt_ms === "-" ? "-" : `${d.rtt_ms} ms`)}</td>
          <td>${rd}</td>
          <td>${ssh}</td>
          <td>${ops}</td>
        </tr>`;
      })
      .join("");
  }

  renderAssistPanel(data.assist);
}

function renderAssistPanel(assist) {
  const panel = document.getElementById("assist-active-panel");
  const stopBtn = document.getElementById("btn-stop-assist");
  const badge = document.getElementById("assist-badge");

  if (!assist || !assist.active) {
    panel.classList.add("hidden");
    stopBtn.classList.add("hidden");
    badge.classList.add("hidden");
    return;
  }

  panel.classList.remove("hidden");
  stopBtn.classList.remove("hidden");
  badge.classList.remove("hidden");

  if (assist.role === "host") {
    const connBadge = assist.remote_connected
      ? `<span class="badge pass">🟢 对端已接入，可直连</span>`
      : `<span class="badge warn">🟡 等待被协助方加入…</span>`;
    panel.innerHTML = `
      <div class="card-header">
        <h3>临时协助隧道运行中（协助方 · --no-tun）</h3>
        ${connBadge}
      </div>
      <div class="muted small">本地映射地址：<strong class="mono">${escapeHtml(assist.local_forward)}</strong> → 远端 RustDesk :21118</div>
      ${assist.pin ? `<div>PIN 口令：<strong class="mono" style="color:var(--amber)">${escapeHtml(assist.pin)}</strong>（请分渠道告知对方）</div>` : ""}
      <pre class="code-block">${escapeHtml(assist.join_command || "")}</pre>
      <div class="actions">
        <button class="btn primary" onclick="openDevice('${escapeHtml(assist.local_forward)}', false)">一键 RustDesk 直连 ${escapeHtml(assist.local_forward)}</button>
        <button class="btn secondary" id="btn-copy-assist-cmd">复制加入命令</button>
        <button class="btn secondary" id="btn-copy-assist-mac">复制 macOS 脚本</button>
        <button class="btn secondary" id="btn-copy-assist-linux">复制 Linux 脚本</button>
      </div>
    `;
    document.getElementById("btn-copy-assist-cmd").onclick = () =>
      copyText(assist.join_command || "", "已复制协助方加入命令");
    document.getElementById("btn-copy-assist-mac").onclick = () =>
      copyText(assist.macos_script || "", "已复制 macOS .command 协助脚本");
    document.getElementById("btn-copy-assist-linux").onclick = () =>
      copyText(assist.linux_script || "", "已复制 Linux .sh 协助脚本");
  } else {
    panel.innerHTML = `
      <div class="card-header">
        <h3>临时协助隧道运行中（被协助方 · --no-tun）</h3>
        <span class="badge pass">🟢 已连接加密协助隧道</span>
      </div>
      <p class="muted small">退出窗口或点击「立即结束并清理隧道」将立刻停止隧道并自动还原 RustDesk 临时配置。</p>
    `;
  }
}

window.openDevice = async (target, viaSsh) => {
  try {
    const msg = await invoke("open_device", { target, viaSsh });
    showToast(msg);
  } catch (err) {
    showToast(`启动失败: ${err}`, true);
  }
};

document.getElementById("btn-refresh-mesh").onclick = async () => {
  await refreshOverview(true);
  showToast("已刷新设备列表并无损同步 ~/.ssh/config");
};

document.getElementById("btn-stop-mesh").onclick = async () => {
  try {
    await invoke("stop_mesh");
    showToast("已停止隔离 TetherDesk 实例（生产 EasyTier 未受影响）");
    await refreshOverview(false);
  } catch (err) {
    showToast(`停止失败: ${err}`, true);
  }
};

document.getElementById("btn-init-mesh").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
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
    const box = document.getElementById("init-result");
    box.classList.remove("hidden");
    box.innerHTML = `
      <div><strong>已初始化网络 ${escapeHtml(res.network_name)}</strong> (${escapeHtml(res.subnet)}, 本机 ${escapeHtml(res.seed_ip)})</div>
      ${res.pin ? `<div>PIN：<strong class="mono" style="color:var(--amber)">${escapeHtml(res.pin)}</strong></div>` : ""}
      <pre class="code-block">${escapeHtml(res.join_command)}</pre>
      <div class="actions">
        <button class="btn secondary small-btn" id="copy-init-tok">复制口令</button>
        <button class="btn secondary small-btn" id="copy-init-cmd">复制一键命令</button>
      </div>
    `;
    document.getElementById("copy-init-tok").onclick = () => copyText(res.token, "已复制配对口令");
    document.getElementById("copy-init-cmd").onclick = () => copyText(res.join_command, "已复制加入命令");
    showToast("加密 P2P 网络初始化成功");
    await refreshOverview(false);
  } catch (err) {
    showToast(`初始化失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
};

document.getElementById("btn-inspect-token").onclick = async () => {
  const tokenStr = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  if (!tokenStr) return showToast("请先粘贴配对口令", true);
  try {
    const p = await invoke("inspect_token", { tokenStr, pin });
    lastJoinPreview = p;
    const box = document.getElementById("join-preview");
    box.classList.remove("hidden");
    if (p.pin_required) {
      box.innerHTML = `<div style="color:var(--amber)">此口令已启用 PIN 加密，请输入 6 位 PIN 后重新预检。</div>`;
    } else {
      box.innerHTML = `
        <div><strong>网络：</strong>${escapeHtml(p.network_name)} (${escapeHtml(p.subnet)}) · 节点数 ${p.peer_count}</div>
        ${
          p.ssh_key_fingerprint
            ? `<div><strong>携带发起方 SSH 公钥：</strong><span class="mono">${escapeHtml(p.ssh_key_fingerprint)}</span> ${escapeHtml(p.ssh_key_comment || "")}</div>
               <label class="checkbox"><input type="checkbox" id="accept-ssh-key-cb" /> 我已核对指纹，允许将该公钥追加至 ~/.ssh/authorized_keys</label>`
            : `<div class="muted">口令未携带 SSH 公钥。</div>`
        }
      `;
    }
  } catch (err) {
    showToast(`口令校验失败: ${err}`, true);
  }
};

document.getElementById("btn-join-mesh").onclick = async (e) => {
  const token = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  if (!token) return showToast("请先粘贴配对口令", true);

  const acceptCb = document.getElementById("accept-ssh-key-cb");
  const acceptSshKey = Boolean(acceptCb && acceptCb.checked);

  const btn = e.currentTarget;
  btn.disabled = true;
  try {
    const res = await invoke("join_mesh", {
      req: {
        token,
        pin,
        fixed_ip: document.getElementById("join-ip").value.trim() || null,
        no_tun: document.getElementById("join-notun").checked,
        accept_ssh_key: acceptSshKey,
      },
    });
    showToast(`已加入 ${res.network_name} (${res.rustdesk_note})`);
    await refreshOverview(true);
  } catch (err) {
    showToast(`加入失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
};

document.getElementById("btn-export-pack").onclick = async () => {
  try {
    const res = await invoke("export_pack", { usePin: false });
    await copyText(res.command, "已复制跨平台一键加入命令到剪贴板");
  } catch (err) {
    showToast(`导出失败: ${err}`, true);
  }
};

document.getElementById("btn-assist-host").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  try {
    const port = parseInt(document.getElementById("assist-port").value, 10) || 21128;
    const usePin = document.getElementById("assist-pin").checked;
    const snap = await invoke("start_assist_host", { port, usePin });
    renderAssistPanel(snap);
    showToast(`零提权协助隧道已就绪 (${snap.local_forward})`);
  } catch (err) {
    showToast(`发起协助失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
};

document.getElementById("btn-assist-join").onclick = async (e) => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const pin = document.getElementById("assist-join-pin").value.trim() || null;
  if (!tokenStr) return showToast("请输入协助口令", true);

  const btn = e.currentTarget;
  btn.disabled = true;
  try {
    const snap = await invoke("start_assist_join", { tokenStr, pin });
    renderAssistPanel(snap);
    showToast("已接入临时协助隧道（退出自动清理）");
  } catch (err) {
    showToast(`接入协助失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
};

document.getElementById("btn-stop-assist").onclick = async () => {
  await invoke("stop_assist");
  renderAssistPanel(null);
  showToast("临时协助隧道已关闭并清理完成");
};

// Doctor view
async function runDoctorUi() {
  const btn = document.getElementById("btn-run-doctor");
  btn.disabled = true;
  try {
    const rep = await invoke("run_doctor");
    const list = document.getElementById("doctor-checks");
    list.innerHTML = rep.checks
      .map((c) => {
        const cls = c.severity === "pass" ? "pass" : c.severity === "warn" ? "warn" : "fail";
        const icon = c.severity === "pass" ? "🟢 PASS" : c.severity === "warn" ? "🟡 WARN" : "🔴 FAIL";
        return `<div class="check-item">
          <div class="check-top">
            <span class="badge ${cls}">${icon}</span>
            <span class="muted small">${escapeHtml(c.category)}</span>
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
            <button class="btn primary small-btn" onclick="applyFix('${escapeHtml(f.kind)}')">确认执行</button>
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
        copyText(rep.proxy_yaml_snippet, "已复制 FlClash / Mihomo YAML 覆写规则");
    } else {
      yamlCard.classList.add("hidden");
    }
  } catch (err) {
    showToast(`体检失败: ${err}`, true);
  } finally {
    btn.disabled = false;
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

// Peers view
async function probePeersUi(apply) {
  const btn = apply
    ? document.getElementById("btn-apply-peers")
    : document.getElementById("btn-probe-peers");
  btn.disabled = true;
  try {
    const sel = await invoke("refresh_peers", { apply });
    const sum = document.getElementById("peers-summary");
    sum.classList.remove("hidden");
    sum.innerHTML = `
      <div><strong>确定性主汇合节点 (blake3)：</strong><span class="mono" style="color:var(--mint)">${escapeHtml(sel.primary.join(", "))}</span></div>
      ${sel.backups.length ? `<div class="muted small">本地最低延迟备份：<span class="mono">${escapeHtml(sel.backups.join(", "))}</span></div>` : ""}
    `;

    const tbody = document.getElementById("peers-tbody");
    tbody.innerHTML = sel.probed
      .map((p) => {
        const badge = p.reachable
          ? `<span class="badge pass">🟢 Alive</span>`
          : `<span class="badge fail">🔴 Dead</span>`;
        return `<tr>
          <td class="mono">${escapeHtml(p.uri)}</td>
          <td class="mono">${escapeHtml(p.resolved_ip || "-")}</td>
          <td>${badge}</td>
          <td class="mono">${p.rtt_ms != null ? `${p.rtt_ms.toFixed(1)} ms` : "-"}</td>
          <td>${p.fake_ip_bypassed ? "是" : "否"}</td>
          <td class="muted small">${escapeHtml(p.reason)}</td>
        </tr>`;
      })
      .join("");
    showToast(apply ? "已完成探活并更新配置" : "公共节点探活完成");
  } catch (err) {
    showToast(`节点探活失败: ${err}`, true);
  } finally {
    btn.disabled = false;
  }
}

document.getElementById("btn-probe-peers").onclick = () => probePeersUi(false);
document.getElementById("btn-apply-peers").onclick = () => probePeersUi(true);

// Initial load + gentle 5s polling for live mesh / assist status
refreshOverview(false);
setInterval(() => refreshOverview(false), 5000);
