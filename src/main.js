// Panel window: session list, top bar, context menus, update banner.

const win = T.window.getCurrentWindow();

let sessions = [];
let filter = store.get("filter", "all");
let showHidden = false;
const flashing = new Set();

const statusLabel = (status) => (["busy", "idle", "shell", "waiting", "blocked"].includes(status) ? t(`status.${status}`) : status);
const pref = (s) => prefs()[s.sessionId] || {};
function setPref(s, patch) {
  const all = prefs();
  all[s.sessionId] = { ...all[s.sessionId], ...patch };
  store.set("prefs", all);
  syncMuted();
  render();
}

// ---------- backend sync ----------

/** Pushes the settings the backend acts on (notifications, close behaviour, instance names). */
function syncBackend() {
  const c = settings();
  invoke("set_settings", {
    settings: {
      notifications: c.notifications, sound: c.sound, notifyDone: c.notifyDone, notifyQuestion: c.notifyQuestion,
      stickyQuestions: c.stickyQuestions, skipWhenFocused: c.skipWhenFocused, minTaskSecs: c.minTask, closeToTray: c.closeToTray,
      instanceNames: c.instanceNames, language: lang(),
    },
  });
}
function syncMuted() {
  const all = prefs();
  invoke("set_muted", { ids: Object.keys(all).filter((id) => all[id].muted) });
}

/** Applies settings to this window (theme, density, top bar state) and the backend. */
function applySettings() {
  const c = settings();
  refreshLanguage();
  const root = document.documentElement;
  if (c.theme === "system") root.removeAttribute("data-theme");
  else root.dataset.theme = c.theme;
  document.body.classList.toggle("compact", c.compact);
  document.body.classList.toggle("no-msg", !c.showMessage);
  win.setAlwaysOnTop(c.alwaysOnTop);
  $("pin").className = "ctl " + (c.alwaysOnTop ? "on" : "");
  $("bell").className = "ctl " + (c.notifications ? "on" : "off");
  $("bell").title = `${t(c.notifications ? "top.notifOn" : "top.notifOff")} · ${t("top.notifTest")}`;
  $("sound").className = "ctl " + (c.sound ? "on" : "off");
  $("sound").title = t(c.sound ? "top.soundOn" : "top.soundOff");
  syncBackend();
  render();
}
function setSetting(key, value) {
  saveSettings({ ...settings(), [key]: value });
  applySettings();
}

// ---------- top bar ----------

$("min").onclick = () => win.minimize();
$("close").onclick = () => win.close(); // the backend hides to tray or quits, per settings
$("pin").onclick = () => setSetting("alwaysOnTop", !settings().alwaysOnTop);
$("bell").onclick = () => setSetting("notifications", !settings().notifications);
$("bell").oncontextmenu = (e) => {
  e.preventDefault();
  e.stopPropagation();
  invoke("test_notification");
};
$("sound").onclick = () => setSetting("sound", !settings().sound);
$("widgetBtn").onclick = () => invoke("toggle_widget", {});
listen("widget", (e) => {
  $("widgetBtn").className = "ctl " + (e.payload ? "on" : "");
  store.set("widgetOpen", e.payload); // restored at the next launch
});

let toastTimer;
function toast(text) {
  const el = $("toast");
  el.textContent = text;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 1600);
}

// ---------- list ----------

const shortPath = (p) => p.replace(/[\\/]+$/, "").split(/[\\/]/).slice(-2).join("/");
const ICON_PIN = '<svg class="mini" viewBox="0 0 24 24"><path d="M12 17v5M9 10.8V4h6v6.8l3 3.2v2H6v-2z"/></svg>';
const ICON_MUTED = '<svg class="mini" viewBox="0 0 24 24"><path d="M11 5 6 9H3v6h3l5 4zM16 9l5 6M21 9l-5 6"/></svg>';

function card(s, cfg) {
  const p = pref(s);
  const title = titleOf(s);
  const detail = isWaiting(s) && meaningful(s.waitingFor)
    ? `<div class="msg ask">${esc(s.waitingFor)}</div>`
    : s.lastMessage ? `<div class="msg">${esc(s.lastMessage)}</div>` : "";
  return `
    <div class="card ${flashing.has(s.key) ? "flash" : ""} ${p.hidden ? "hidden-s" : ""}" data-key="${esc(s.key)}" title="${esc(t("list.cardHint"))}&#10;${esc(s.cwd)}">
      <span class="dot ${esc(s.status)}"></span>
      <span class="name">${p.pinned ? ICON_PIN : ""}${esc(title)}${p.muted ? ICON_MUTED : ""}</span>
      <span class="meta-r"><span class="badge">${esc(instanceName(s.instance, cfg))}</span>${s.kind === "bg" ? '<span class="badge">bg</span>' : ""}<span data-t="${s.statusUpdatedAt}">${ago(s.statusUpdatedAt)}</span></span>
      <div class="sub"><span class="status ${esc(s.status)}">${esc(statusLabel(s.status))}</span><span>·</span><span class="path">${esc(shortPath(s.cwd))}${title !== s.name ? " · " + esc(s.name) : ""}</span></div>
      ${detail}
    </div>`;
}

function render() {
  const cfg = settings();
  const instances = [...new Set(sessions.map((s) => s.instance))].sort();
  if (filter !== "all" && !instances.includes(filter)) filter = "all";

  const count = (i) => sessions.filter((s) => i === "all" || s.instance === i).length;
  $("filters").innerHTML = ["all", ...instances]
    .map((i) => `<button class="chip ${i === filter ? "active" : ""}" data-f="${esc(i)}">${i === "all" ? esc(t("list.all")) : esc(instanceName(i, cfg))}<b>${count(i)}</b></button>`)
    .join("");
  $("filters").hidden = instances.length < 2;

  const busy = sessions.filter((s) => s.status === "busy").length;
  const waiting = sessions.filter(isWaiting).length;
  $("askCount").textContent = waiting;
  $("askCount").hidden = waiting === 0;
  $("busyCount").textContent = busy;
  $("busyCount").className = "pill" + (busy ? "" : " zero");

  const list = sessions
    .filter((s) => filter === "all" || s.instance === filter)
    .filter((s) => cfg.showBg || s.kind !== "bg")
    .filter((s) => showHidden || !pref(s).hidden)
    .sort((a, b) => (pref(b).pinned ? 1 : 0) - (pref(a).pinned ? 1 : 0));
  $("empty").hidden = list.length > 0;
  $("list").innerHTML = list.map((s) => card(s, cfg)).join("");
}

$("filters").onclick = (e) => {
  const b = e.target.closest(".chip");
  if (!b) return;
  filter = b.dataset.f;
  store.set("filter", filter);
  render();
};

async function copy(text, message) {
  try {
    await navigator.clipboard.writeText(text);
    toast(message);
  } catch {
    toast(t("toast.copyFailed"));
  }
}
async function focusSession(s) {
  const ok = await invoke("focus_session", { key: s.key }).catch(() => false);
  if (!ok) toast(t("toast.terminalNotFound"));
}
const sessionAt = (el) => {
  const c = el.closest(".card");
  return c && sessions.find((x) => x.key === c.dataset.key);
};
$("list").onclick = (e) => {
  const s = sessionAt(e.target);
  if (s) focusSession(s);
};

// ---------- context menu ----------

const ICONS = {
  focus: '<path d="M4 8V4h4M20 8V4h-4M4 16v4h4M20 16v4h-4"/>',
  copy: '<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V5a1 1 0 0 1 1-1h9"/>',
  id: '<path d="M4 9h16M4 15h16M10 3 8 21M16 3l-2 18"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  code: '<path d="m8 8-4 4 4 4M16 8l4 4-4 4M14 4l-4 16"/>',
  edit: '<path d="M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4"/>',
  pin: '<path d="M12 17v5M9 10.8V4h6v6.8l3 3.2v2H6v-2z"/>',
  bell: '<path d="M6 8a6 6 0 1 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0"/>',
  mute: '<path d="M6 8a6 6 0 0 1 9.5-4.9M18 8c0 7 3 9 3 9H9M3 17s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0M3 3l18 18"/>',
  eye: '<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  hide: '<path d="M3 3l18 18M10.6 5.1A9.8 9.8 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3 3.8M6.6 6.6C3.8 8.4 2 12 2 12s3.5 7 10 7c1.8 0 3.4-.5 4.8-1.3"/>',
  test: '<path d="M22 2 11 13M22 2l-7 20-4-9-9-4z"/>',
  widget: '<rect x="3" y="14" width="18" height="6" rx="2"/><path d="M6 10h12M8 6h8"/>',
};
const menu = document.createElement("div");
menu.className = "menu";
menu.hidden = true;
document.body.appendChild(menu);

function openMenu(x, y, items) {
  menu.innerHTML = items
    .map((it, i) =>
      it === "-" ? '<div class="menu-sep"></div>'
      : it.header ? `<div class="menu-head">${esc(it.header)}</div>`
      : `<button class="menu-item" data-i="${i}"><svg viewBox="0 0 24 24">${ICONS[it.icon] || ""}</svg><span>${esc(it.label)}</span>${it.hint ? `<kbd>${esc(it.hint)}</kbd>` : ""}</button>`)
    .join("");
  menu.hidden = false;
  const r = menu.getBoundingClientRect();
  menu.style.left = Math.max(6, Math.min(x, innerWidth - r.width - 6)) + "px";
  menu.style.top = Math.max(6, Math.min(y, innerHeight - r.height - 6)) + "px";
  menu.onclick = (e) => {
    const b = e.target.closest(".menu-item");
    if (!b) return;
    closeMenu();
    items[+b.dataset.i].run();
  };
}
const closeMenu = () => (menu.hidden = true);
addEventListener("mousedown", (e) => !menu.contains(e.target) && closeMenu());
addEventListener("keydown", (e) => e.key === "Escape" && closeMenu());
addEventListener("blur", closeMenu);

function rename(s) {
  const name = document.querySelector(`.card[data-key="${CSS.escape(s.key)}"] .name`);
  if (!name) return;
  name.innerHTML = `<input class="rename" value="${esc(titleOf(s))}" />`;
  const input = name.querySelector("input");
  input.onclick = (e) => e.stopPropagation();
  input.focus();
  input.select();
  let done = false;
  const finish = (save) => {
    if (done) return;
    done = true;
    if (save) setPref(s, { alias: input.value.trim() || undefined });
    else render();
  };
  input.onkeydown = (e) => {
    if (e.key === "Enter") finish(true);
    if (e.key === "Escape") finish(false);
  };
  input.onblur = () => finish(true);
}

function sessionMenu(s) {
  const p = pref(s);
  return [
    { header: titleOf(s) },
    { icon: "focus", label: t("menu.focus"), hint: t("menu.click"), run: () => focusSession(s) },
    { icon: "copy", label: t("menu.copyResume"), run: () => copy(s.resumeCommand, t("toast.resumeCopied")) },
    { icon: "id", label: t("menu.copyId"), run: () => copy(s.sessionId, t("toast.idCopied")) },
    "-",
    { icon: "folder", label: t("menu.openFolder"), run: () => invoke("open_folder", { key: s.key }).catch(() => toast(t("toast.folderFailed"))) },
    { icon: "code", label: t("menu.openVscode"), run: () => invoke("open_vscode", { key: s.key }).catch(() => toast(t("toast.vscodeMissing"))) },
    "-",
    { icon: "edit", label: t("menu.rename"), run: () => rename(s) },
    { icon: "pin", label: t(p.pinned ? "menu.unpin" : "menu.pin"), run: () => setPref(s, { pinned: !p.pinned }) },
    { icon: p.muted ? "bell" : "mute", label: t(p.muted ? "menu.unmute" : "menu.mute"), run: () => setPref(s, { muted: !p.muted }) },
    { icon: p.hidden ? "eye" : "hide", label: t(p.hidden ? "menu.unhide" : "menu.hide"), run: () => setPref(s, { hidden: !p.hidden }) },
  ];
}

function backgroundMenu() {
  const hidden = sessions.filter((x) => pref(x).hidden).length;
  const onTop = settings().alwaysOnTop;
  return [
    { icon: showHidden ? "hide" : "eye", label: showHidden ? t("menu.hideHidden") : t("menu.showHidden", { n: hidden }), run: () => { showHidden = !showHidden; render(); } },
    { icon: "test", label: t("menu.test"), run: () => invoke("test_notification") },
    { icon: "widget", label: t("menu.widget"), run: () => invoke("toggle_widget", {}) },
    { icon: "pin", label: t(onTop ? "menu.notOnTop" : "menu.onTop"), run: () => setSetting("alwaysOnTop", !onTop) },
  ];
}

document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  if (!$("sheet").hidden || !$("stats").hidden) return;
  const s = sessionAt(e.target);
  if (s) openMenu(e.clientX, e.clientY, sessionMenu(s));
  else if (!e.target.closest(".topbar") || e.target.closest(".brand")) openMenu(e.clientX, e.clientY, backgroundMenu());
});

// ---------- updates ----------

const UPDATE_EVERY = 6 * 3600 * 1000;
let updateVersion = null;

async function checkUpdate(manual = false) {
  try {
    const u = await invoke("check_update");
    if (u) {
      updateVersion = u.version;
      $("updateText").textContent = t("update.available", { v: u.version });
      $("update").hidden = false;
    }
    return u;
  } catch (err) {
    if (manual) throw err;
    return null;
  }
}
$("updateInstall").onclick = async () => {
  $("updateInstall").disabled = true;
  $("updateText").textContent = t("update.downloading");
  try {
    await invoke("install_update"); // restarts the app when done
  } catch {
    $("updateText").textContent = t("update.failed");
    $("updateInstall").disabled = false;
  }
};
$("updateClose").onclick = () => ($("update").hidden = true);
listen("update-progress", ({ payload }) => {
  if (payload.total) $("updateText").textContent = t("update.progress", { p: Math.round((payload.downloaded / payload.total) * 100) });
});

// ---------- start ----------

window.claudock = { applySettings, setSetting, toast, checkUpdate, get updateVersion() { return updateVersion; } };

listen("sessions", (e) => {
  sessions = e.payload;
  render();
});
listen("finished", (e) => {
  flashing.add(e.payload);
  setTimeout(() => flashing.delete(e.payload), 2500);
});
addEventListener("storage", (e) => {
  if (e.key === "settings") applySettings();
  if (e.key === "prefs") render();
});
tickTimestamps();

(async () => {
  applySettings();
  syncMuted();
  sessions = await invoke("get_sessions");
  render();
  if (settings().widgetOnStart && store.get("widgetOpen", false)) invoke("toggle_widget", { show: true });
  if (settings().autoUpdate) {
    setTimeout(checkUpdate, 8000);
    setInterval(() => settings().autoUpdate && checkUpdate(), UPDATE_EVERY);
  }
})();
