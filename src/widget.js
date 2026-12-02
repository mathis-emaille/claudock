// Widget window: a bar or a card that stays on top, with a detail panel
// revealed on hover. Geometry is computed per monitor (scale factor, work area).
//
// The window always has the size of the fully open widget and never resizes on
// hover: a resize makes WebView2 show a stale frame for a moment, seen as a
// flicker or a jump. Instead, a window region limits the visible and clickable
// part to the bar, and grows to include the detail panel while it is open.

const win = T.window.getCurrentWindow();
const cfg = settings;
const get = store.get;
const set = store.set;
const PAD = 4, GAP = 6, ANIM = 330;

let sessions = [];
const flashing = new Set();
let mon = null;          // monitor the widget lives on
let sf = 1;              // its scale factor
let anchor = get("widget.anchor", null); // physical top-left of the collapsed window
let expanded = false;
let hovering = false;
let dir = "up";
let openT, closeT, closeAnimT;
let bounds = null;       // physical bounds last applied: { x, y, w, h, colH }
const ownMoves = [];     // positions we set ourselves, to tell them from user drags

// ---------- helpers ----------
const raf2 = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
const isAsk = isWaiting;
function visibleSessions() {
  const c = cfg(), p = prefs();
  return sessions.filter((s) => !(p[s.sessionId] || {}).hidden && (c.showBg || s.kind !== "bg"));
}

// ---------- monitor-aware geometry ----------
const area = (m) => m.workArea || { position: m.position, size: m.size };
async function locateMonitor() {
  try {
    const all = await T.window.availableMonitors();
    const inside = (m, x, y) => x >= m.position.x && x < m.position.x + m.size.width && y >= m.position.y && y < m.position.y + m.size.height;
    mon = (anchor && all.find((m) => inside(m, anchor.x + 10, anchor.y + 10))) || (await T.window.currentMonitor()) || (await T.window.primaryMonitor()) || all[0] || null;
  } catch { mon = null; }
  sf = mon ? mon.scaleFactor : (window.devicePixelRatio || 1);
}
const monLogicalW = () => (mon ? mon.size.width / sf : 1920);
function widthL() {
  const c = cfg();
  const want = c.widgetMode === "bar" ? c.widgetWidth : c.widgetCardWidth;
  return Math.round(clamp(want, 180, monLogicalW() - 16));
}
function baseHL() {
  const c = cfg();
  return clamp(c.widgetSlim && c.widgetMode === "bar" ? Math.min(c.widgetHeight, 26) : c.widgetHeight, 20, 72);
}
const collapsedHL = () => baseHL() + PAD * 2;
const hasDetail = () => !(cfg().widgetMode === "bar" && !cfg().widgetHover);
const isStatic = () => cfg().widgetMode === "card" && !cfg().widgetHover;

/** keep the collapsed widget fully on its monitor */
function clampAnchor() {
  if (!mon || !anchor) return;
  const w = widthL() * sf, h = collapsedHL() * sf;
  anchor = {
    x: Math.round(clamp(anchor.x, mon.position.x, mon.position.x + mon.size.width - w)),
    y: Math.round(clamp(anchor.y, mon.position.y, mon.position.y + mon.size.height - h)),
  };
}

function computeDir() {
  const want = cfg().widgetDir;
  if (want !== "auto" || !mon || !anchor) return want === "auto" ? "up" : want;
  return anchor.y + (collapsedHL() * sf) / 2 > mon.position.y + mon.size.height / 2 ? "up" : "down";
}

/** room (logical px) available for the detail panel in the current direction */
function roomL() {
  if (!mon || !anchor) return 400;
  const a = area(mon);
  const top = Math.min(a.position.y, mon.position.y + mon.size.height);
  const bottom = Math.max(a.position.y + a.size.height, mon.position.y);
  const px = dir === "up" ? anchor.y - top : bottom - (anchor.y + collapsedHL() * sf);
  return Math.max(80, px / sf - GAP - 8);
}

/** max height (logical) of the session list, also used as its CSS max-height */
const listMaxL = () => Math.min(cfg().widgetDetailMax, roomL());
/** logical height of the window: the bar plus room for the open detail panel */
const fullHL = () => collapsedHL() + (hasDetail() ? GAP + listMaxL() + 2 : 0);

/** Places and sizes the window for the current anchor and direction (not on hover). */
async function applyBounds() {
  if (!anchor) return;
  const h = Math.round(fullHL() * sf), w = Math.round(widthL() * sf), colH = Math.round(collapsedHL() * sf);
  const y = dir === "up" ? anchor.y - (h - colH) : anchor.y;
  const same = bounds && bounds.x === anchor.x && bounds.y === y && bounds.w === w && bounds.h === h;
  bounds = { x: anchor.x, y, w, h, colH };
  if (same) return;
  ownMoves.push({ x: anchor.x, y, t: Date.now() });
  try { await invoke("widget_bounds", { x: anchor.x, y, w, h }); } catch {}
}

/** Visible, clickable part of the window: the bar, plus the detail panel while open. */
let region = "";
async function applyRegion() {
  const r = $("base").getBoundingClientRect();
  let top = r.top, bottom = r.bottom;
  if (hasDetail() && (expanded || isStatic())) {
    const d = $("detail").getBoundingClientRect(); // the section is never transformed
    top = Math.min(top, d.top);
    bottom = Math.max(bottom, d.bottom);
  }
  const k = window.devicePixelRatio || sf;
  const x = 0, y = Math.max(0, Math.floor((top - PAD) * k));
  const w = Math.ceil(innerWidth * k), h = Math.ceil((bottom + PAD) * k) - y;
  const key = `${x},${y},${w},${h}`;
  if (key === region) return;
  region = key;
  try { await invoke("widget_region", { x, y, w, h }); } catch {}
}
let regionQ = false;
function scheduleRegion() {
  if (regionQ) return;
  regionQ = true;
  requestAnimationFrame(() => { regionQ = false; if (!closeAnimT) applyRegion(); });
}

/** Re-applies the whole geometry (after a setting, monitor or direction change). */
async function relayout() {
  render();
  await applyBounds();
  await raf2();
  region = "";
  await applyRegion();
}

// ---------- render ----------
/** Replaces the markup only when it changed, so running animations are not restarted. */
function setHTML(el, html) {
  if (el._html === html) return;
  el._html = html;
  el.innerHTML = html;
  fillTimes(el);
}

function renderBase(vis) {
  const c = cfg(), p = prefs();
  const busy = vis.filter((s) => s.status === "busy");
  const asks = vis.filter(isAsk);
  const idle = vis.length - busy.length - asks.length;
  const counts = vis.length === 0
    ? `<span class="c none">${esc(t("w.none"))}</span>`
    : [asks.length && `<span class="c ask" title="${esc(t("w.countWaiting"))}"><i></i>${asks.length}</span>`,
       busy.length && `<span class="c busy" title="${esc(t("w.countRunning"))}"><i></i>${busy.length}</span>`,
       idle && `<span class="c idle" title="${esc(t("w.countDone"))}"><i></i>${idle}</span>`].filter(Boolean).join("");

  if (c.widgetMode === "card") {
    setHTML($("base"), `${LOGO}<div class="counts">${counts}</div><div class="spacer"></div>
      <button class="w-btn" data-a="close" title="${esc(t("w.close"))}"><svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></svg></button>`);
    return;
  }
  const parts = [LOGO];
  if (c.barCounts) parts.push(`<div class="counts">${counts}</div>`);
  if (c.barDots && vis.length) parts.push('<span class="vsep"></span>', `<div class="dots">${vis.slice(0, 20).map((s) => `<span class="dot ${esc(s.status)}"></span>`).join("")}</div>`);
  if (c.barFocus) {
    parts.push('<span class="vsep"></span>');
    const ask = asks[0];
    const run = busy.slice().sort((a, b) => a.statusUpdatedAt - b.statusUpdatedAt)[0];
    if (ask) parts.push(`<div class="focus ask"><b>${esc(titleOf(ask, p))}</b><span class="ft">${esc(meaningful(ask.waitingFor) ? ask.waitingFor : t("status.waiting"))}</span></div>`);
    else if (run) parts.push(`<div class="focus"><b>${esc(titleOf(run, p))}</b>${c.barStatus ? `<span class="ft">${esc(t("w.running"))}</span>` : ""}<span class="tm" data-tp="${run.statusUpdatedAt}"></span></div>`);
    else parts.push(`<div class="focus"><span class="ft">${vis.length ? t("w.calm") : t("w.none")}</span></div>`);
  } else parts.push('<div class="spacer"></div>');
  setHTML($("base"), parts.join(""));
}

function renderList(vis) {
  const c = cfg(), p = prefs();
  const shown = vis.filter((s) => c.widgetIdle || s.status === "busy" || isAsk(s));
  const items = shown.slice(0, c.widgetMax);
  setHTML($("list"), items.length === 0
    ? `<li class="none-msg">${vis.length ? t("w.nothingRunning") : t("list.empty")}</li>`
    : items.map((s) => {
        const sub = isAsk(s) && meaningful(s.waitingFor) ? "→ " + s.waitingFor : s.lastMessage || "";
        return `<li class="w-item ${esc(s.status)} ${flashing.has(s.key) ? "flash" : ""}" data-key="${esc(s.key)}" title="${esc(titleOf(s, p))}\n${esc(s.cwd)}">
          <span class="dot ${esc(s.status)}"></span><span class="t">${esc(titleOf(s, p))}</span>
          <span class="m"><span class="inst">${esc(instanceName(s.instance, c))}</span><span data-t="${s.statusUpdatedAt}"></span></span>
          ${sub ? `<span class="sub">${esc(sub)}</span>` : ""}</li>`;
      }).join("") + (shown.length > items.length ? `<li class="more">${esc(t("w.more", { n: shown.length - items.length }))}</li>` : ""));
}

function bgClass(c) {
  if (c.widgetBg !== "auto") return `bg-${c.widgetBg}`;
  const light = c.theme === "light" || (c.theme === "system" && matchMedia("(prefers-color-scheme: light)").matches);
  return light ? "bg-light" : "";
}

function render() {
  const c = cfg();
  const st = document.documentElement.style;
  st.setProperty("--op", c.widgetOpacity);
  st.setProperty("--h", baseHL() + "px");
  st.setProperty("--r", clamp(c.widgetRadius, 0, baseHL() / 2) + "px");
  st.setProperty("--fs", clamp(c.widgetFont, 9, 18) + "px");
  document.body.className = [
    `mode-${c.widgetMode}`, `dir-${dir}`, bgClass(c),
    c.widgetBorder ? "" : "no-border", c.widgetShadow ? "shadow" : "", c.widgetLogo ? "" : "no-logo",
    c.widgetDetailMsg ? "" : "compact-list", hasDetail() ? "" : "no-detail",
    isStatic() ? "static" : "", expanded && hovering && !isStatic() ? "open" : "",
  ].filter(Boolean).join(" ");
  const vis = visibleSessions();
  renderBase(vis);
  renderList(vis);
  $("list").style.maxHeight = listMaxL() + "px";
  scheduleRegion(); // the open detail may have grown or shrunk
}

// ---------- hover expand / collapse ----------
// Only the region is hit-tested, so mouseenter/mouseleave follow what is visible.
async function expand() {
  if (!hasDetail() || isStatic() || !hovering) return;
  clearTimeout(closeAnimT); closeAnimT = null;
  if (!expanded) {
    expanded = true;
    await applyRegion(); // reveal area first, then animate inside it
    await raf2();
  }
  if (hovering) document.body.classList.add("open");
}
function collapse() {
  if (!expanded || hovering) return;
  document.body.classList.remove("open");
  clearTimeout(closeAnimT);
  closeAnimT = setTimeout(() => {
    closeAnimT = null;
    if (hovering) return;
    expanded = false;
    applyRegion();
  }, ANIM);
}
document.addEventListener("mouseenter", () => {
  hovering = true;
  clearTimeout(closeT);
  openT = setTimeout(expand, 120);
});
document.addEventListener("mouseleave", () => {
  hovering = false;
  clearTimeout(openT);
  closeT = setTimeout(collapse, 280);
});

// ---------- drag / monitor changes ----------
let moveT;
win.onMoved(({ payload }) => {
  const now = Date.now();
  while (ownMoves.length && now - ownMoves[0].t > 2000) ownMoves.shift();
  if (ownMoves.some((m) => Math.abs(m.x - payload.x) <= 1 && Math.abs(m.y - payload.y) <= 1)) return;
  if (!bounds) return;
  // dragged by the user: the bar sits at the bottom of the window when it opens upwards
  anchor = { x: payload.x, y: dir === "up" ? payload.y + bounds.h - bounds.colH : payload.y };
  bounds = { ...bounds, x: payload.x, y: payload.y };
  clearTimeout(moveT);
  moveT = setTimeout(async () => {
    await locateMonitor();
    clampAnchor();
    set("widget.anchor", anchor);
    dir = computeDir();
    relayout();
  }, 250);
});
win.onScaleChanged(async () => { await locateMonitor(); relayout(); });

// ---------- placement ----------
/** pos: 0..100 along the taskbar (or "left"/"right"), vertically centred in it */
async function snapToTaskbar(pos = 0) {
  if (pos === "left") pos = 0;
  if (pos === "right") pos = 100;
  pos = clamp(+pos || 0, 0, 100);
  await locateMonitor();
  if (!mon) return;
  const a = area(mon);
  const monBottom = mon.position.y + mon.size.height;
  const tb = monBottom - (a.position.y + a.size.height);
  const h = collapsedHL() * sf, w = widthL() * sf, m = 8 * sf;
  const y = tb >= h * 0.8 ? monBottom - tb + (tb - h) / 2 : monBottom - h - m; // hidden/absent taskbar: just above the edge
  const x = mon.position.x + m + (mon.size.width - w - 2 * m) * (pos / 100);
  anchor = { x: Math.round(x), y: Math.round(y) };
  clampAnchor();
  set("widget.anchor", anchor);
  expanded = false; document.body.classList.remove("open");
  dir = computeDir();
  await relayout();
}
async function defaultPlace() {
  await locateMonitor();
  if (cfg().widgetMode === "bar") return snapToTaskbar(cfg().widgetTaskbarPos ?? 2);
  anchor = mon ? { x: Math.round(mon.position.x + mon.size.width - (widthL() + 24) * sf), y: Math.round(mon.position.y + 24 * sf) } : { x: 100, y: 100 };
  clampAnchor();
  set("widget.anchor", anchor);
}

// ---------- interactions ----------
$("list").onclick = (e) => { const li = e.target.closest(".w-item"); if (li) invoke("focus_session", { key: li.dataset.key }); };
$("base").addEventListener("mousedown", (e) => {
  const b = e.target.closest(".w-btn");
  if (b && b.dataset.a === "close") { e.stopPropagation(); invoke("toggle_widget", { show: false }); }
}, true);
$("base").ondblclick = () => invoke("show_panel");

document.addEventListener("contextmenu", async (e) => {
  e.preventDefault();
  const { Menu, MenuItem, PredefinedMenuItem } = T.menu;
  const c = cfg();
  const setCfg = (patch) => { set("settings", { ...get("settings", {}), ...patch }); onSettings(); };
  const menu = await Menu.new({ items: [
    await MenuItem.new({ text: t("w.openPanel"), action: () => invoke("show_panel") }),
    await MenuItem.new({ text: t("w.settings"), action: () => invoke("show_panel").then(() => set("panel.cmd", { cmd: "settings", tab: "widget", t: Date.now() })) }),
    await PredefinedMenuItem.new({ item: "Separator" }),
    await MenuItem.new({ text: c.widgetMode === "bar" ? t("w.toCard") : t("w.toBar"), action: () => setCfg({ widgetMode: c.widgetMode === "bar" ? "card" : "bar" }) }),
    await MenuItem.new({ text: c.widgetHover ? t("w.hoverOff") : t("s.hover"), action: () => setCfg({ widgetHover: !c.widgetHover }) }),
    await MenuItem.new({ text: t("s.snap"), action: () => snapToTaskbar(cfg().widgetTaskbarPos ?? 2) }),
    await PredefinedMenuItem.new({ item: "Separator" }),
    await MenuItem.new({ text: t("w.close"), action: () => invoke("toggle_widget", { show: false }) }),
  ] });
  await menu.popup();
});

function onSettings() {
  refreshLanguage();
  expanded = false; document.body.classList.remove("open");
  clampAnchor(); dir = computeDir(); relayout();
}
addEventListener("storage", (e) => {
  if (e.key === "widget.cmd" && e.newValue) {
    const { cmd, arg } = JSON.parse(e.newValue);
    if (cmd === "snap") snapToTaskbar(arg);
    if (cmd === "reset") { anchor = null; defaultPlace().then(onSettings); }
    return;
  }
  if (e.key === "settings" || e.key === "prefs") {
    // slider moves are handled by the "snap" command; don't reset geometry for them
    const prev = e.oldValue ? JSON.parse(e.oldValue) : {}, next = e.newValue ? JSON.parse(e.newValue) : {};
    const changed = Object.keys({ ...prev, ...next }).filter((k) => prev[k] !== next[k]);
    if (changed.length === 1 && changed[0] === "widgetTaskbarPos") return;
    onSettings();
  }
});
matchMedia("(prefers-color-scheme: light)").addEventListener("change", render);

tickTimestamps();
listen("sessions", (e) => { sessions = e.payload; render(); });
listen("finished", (e) => {
  flashing.add(e.payload);
  const base = $("base");
  base.classList.remove("flash");
  void base.offsetWidth; // restart the animation
  base.classList.add("flash");
  setTimeout(() => { flashing.delete(e.payload); base.classList.remove("flash"); render(); }, 2500);
});

(async () => {
  refreshLanguage();
  await locateMonitor();
  sessions = await invoke("get_sessions").catch(() => []);
  if (!anchor) await defaultPlace();
  else { clampAnchor(); set("widget.anchor", anchor); }
  dir = computeDir();
  await relayout();
  await win.show();
})();
