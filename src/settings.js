// Settings sheet: tabs built from a schema, live widget preview, about page.
(() => {
  const app = window.claudock;
  const LINKS = {
    repo: "https://github.com/mathis-emaille/claudock",
    issues: "https://github.com/mathis-emaille/claudock/issues",
    author: "https://github.com/mathis-emaille",
    support: "https://paypal.me/MathisEma",
  };

  let cfg = settings();
  let tab = "notif";
  let instances = [];
  let version = "";
  let updateStatus = "";
  const ext = { autostart: false, telemetry: true }; // values owned by the backend

  // Values that are not plain settings.
  const EXT = {
    autostart: (v) => invoke("set_autostart", { enabled: v }).catch(() => app.toast(t("toast.autostartFailed"))),
    telemetry: (v) => invoke("set_telemetry", { enabled: v }),
  };
  const val = (k) => (k in EXT ? ext[k] : cfg[k]);
  function setVal(k, v) {
    if (k in EXT) {
      ext[k] = v;
      return EXT[k](v);
    }
    cfg = { ...settings(), [k]: v };
    saveSettings(cfg);
    app.applySettings();
  }

  function widgetCmd(cmd, arg, open = true) {
    store.set("widget.cmd", { cmd, arg, t: Date.now() });
    if (open) invoke("toggle_widget", { show: true });
  }
  const isBar = () => cfg.widgetMode === "bar";
  const hasDetail = () => cfg.widgetHover || !isBar();

  async function checkNow() {
    updateStatus = t("s.checking");
    paint(true);
    try {
      const u = await app.checkUpdate(true);
      updateStatus = u ? t("s.updateFound", { v: u.version }) : t("s.upToDate");
    } catch {
      updateStatus = t("s.checkFailed");
    }
    paint(true);
  }

  function setInstanceName(label, name) {
    const names = { ...settings().instanceNames };
    if (name) names[label] = name;
    else delete names[label];
    setVal("instanceNames", names);
  }

  // ---------- schema ----------

  const TABS = [
    { id: "notif", label: "tab.notif", icon: '<path d="M6 8a6 6 0 1 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0"/>' },
    { id: "look", label: "tab.look", icon: '<circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 0 0 18z" fill="currentColor"/>' },
    { id: "widget", label: "tab.widget", icon: '<rect x="3" y="14" width="18" height="6" rx="2"/><path d="M6 10h12M8 6h8"/>' },
    { id: "system", label: "tab.system", icon: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>' },
    { id: "about", label: "tab.about", icon: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>' },
  ];

  const SCHEMA = {
    notif: () => [
      { title: t("s.general"), items: [
        { t: "toggle", k: "notifications", label: t("s.notifications"), hint: t("s.notificationsHint") },
        { t: "toggle", k: "sound", label: t("s.sound"), hint: t("s.soundHint") },
        { t: "toggle", k: "skipWhenFocused", label: t("s.skipFocused"), hint: t("s.skipFocusedHint") },
      ] },
      { title: t("s.when"), items: [
        { t: "toggle", k: "notifyDone", label: t("s.done"), hint: t("s.doneHint") },
        { t: "seg", k: "minTask", label: t("s.minTask"), hint: t("s.minTaskHint"), opts: [["0", t("s.always")], ["10", "10 s"], ["30", "30 s"], ["60", "1 min"], ["300", "5 min"]], show: () => cfg.notifyDone },
        { t: "toggle", k: "notifyQuestion", label: t("s.question"), hint: t("s.questionHint") },
        { t: "toggle", k: "stickyQuestions", label: t("s.sticky"), hint: t("s.stickyHint"), show: () => cfg.notifyQuestion },
      ] },
      { items: [{ t: "action", label: t("s.sendTest"), btn: t("s.test"), run: () => invoke("test_notification") }] },
    ],
    look: () => [
      { title: t("s.language"), items: [
        { t: "seg", k: "language", label: t("s.language"), opts: [["auto", t("s.languageAuto")], ...LANGUAGES] },
      ] },
      { title: t("s.theme"), items: [
        { t: "seg", k: "theme", label: t("s.appTheme"), opts: [["system", t("s.languageAuto")], ["dark", t("s.themeDark")], ["light", t("s.themeLight")]] },
      ] },
      { title: t("s.list"), items: [
        { t: "toggle", k: "compact", label: t("s.compact"), hint: t("s.compactHint") },
        { t: "toggle", k: "showMessage", label: t("s.showMessage") },
        { t: "toggle", k: "showBg", label: t("s.showBg"), hint: t("s.showBgHint") },
      ] },
      { title: t("s.instances"), items: instances.length
        ? instances.map((i) => ({ t: "text", label: i.label, hint: i.path, value: cfg.instanceNames[i.label] || "", placeholder: i.label, set: (v) => setInstanceName(i.label, v) }))
        : [{ t: "note", label: t("s.noInstances") }] },
    ],
    widget: () => [
      { preview: true },
      { items: [
        { t: "action", label: t("tab.widget"), hint: t("s.widgetHint"), btn: t("s.toggle"), primary: true, run: () => invoke("toggle_widget", {}) },
        { t: "toggle", k: "widgetOnStart", label: t("s.widgetOnStart") },
      ] },
      { title: t("s.layout"), items: [
        { t: "seg", k: "widgetMode", label: t("s.style"), opts: [["bar", t("s.bar")], ["card", t("s.card")]] },
        { t: "range", k: "widgetWidth", label: t("s.width"), min: 200, max: 1000, step: 10, unit: "px", show: isBar },
        { t: "range", k: "widgetCardWidth", label: t("s.width"), min: 200, max: 600, step: 10, unit: "px", show: () => !isBar() },
        { t: "range", k: "widgetHeight", label: t("s.height"), min: 20, max: 64, step: 1, unit: "px" },
      ] },
      { title: t("s.style"), items: [
        { t: "seg", k: "widgetBg", label: t("s.background"), opts: [["auto", t("s.languageAuto")], ["dark", t("s.themeDark")], ["graphite", t("s.bgGraphite")], ["black", t("s.bgBlack")], ["light", t("s.themeLight")]] },
        { t: "range", k: "widgetOpacity", label: t("s.opacity"), min: 0.3, max: 1, step: 0.01, fmt: (v) => Math.round(v * 100) + " %" },
        { t: "range", k: "widgetRadius", label: t("s.radius"), min: 0, max: 32, step: 1, unit: "px" },
        { t: "range", k: "widgetFont", label: t("s.fontSize"), min: 9, max: 18, step: 0.5, unit: "px" },
        { t: "toggle", k: "widgetBorder", label: t("s.border") },
        { t: "toggle", k: "widgetShadow", label: t("s.shadow") },
        { t: "toggle", k: "widgetLogo", label: t("s.logo") },
      ] },
      { title: t("s.barContent"), show: isBar, items: [
        { t: "toggle", k: "barCounts", label: t("s.counts"), hint: t("s.countsHint") },
        { t: "toggle", k: "barDots", label: t("s.dots"), hint: t("s.dotsHint") },
        { t: "toggle", k: "barFocus", label: t("s.focus"), hint: t("s.focusHint") },
        { t: "toggle", k: "barStatus", label: t("s.statusLabel"), show: () => cfg.barFocus },
      ] },
      { title: t("s.detail"), items: [
        { t: "toggle", k: "widgetHover", label: t("s.hover"), hint: isBar() ? t("s.hoverHintBar") : t("s.hoverHintCard") },
        { t: "seg", k: "widgetDir", label: t("s.direction"), hint: t("s.directionHint"), opts: [["auto", t("s.languageAuto")], ["up", t("s.dirUp")], ["down", t("s.dirDown")]], show: () => cfg.widgetHover },
        { t: "seg", k: "widgetMax", label: t("s.maxSessions"), opts: [["3", "3"], ["6", "6"], ["10", "10"], ["20", "20"]], show: hasDetail },
        { t: "range", k: "widgetDetailMax", label: t("s.maxHeight"), hint: t("s.maxHeightHint"), min: 120, max: 800, step: 10, unit: "px", show: hasDetail },
        { t: "toggle", k: "widgetIdle", label: t("s.includeIdle"), show: hasDetail },
        { t: "toggle", k: "widgetDetailMsg", label: t("s.detailMsg"), show: hasDetail },
      ] },
      { title: t("s.position"), items: [
        { t: "range", k: "widgetTaskbarPos", label: t("s.taskbarPos"), hint: t("s.taskbarPosHint"), min: 0, max: 100, step: 1, unit: "%", live: (v) => widgetCmd("snap", v, false) },
        { t: "action", label: t("s.snap"), hint: t("s.snapHint"), btn: t("s.place"), run: () => widgetCmd("snap", cfg.widgetTaskbarPos) },
        { t: "action", label: t("s.defaultPos"), btn: t("s.resetBtn"), run: () => widgetCmd("reset") },
      ] },
    ],
    system: () => [
      { title: t("s.window"), items: [
        { t: "toggle", k: "alwaysOnTop", label: t("top.onTop") },
        { t: "toggle", k: "closeToTray", label: t("s.closeToTray"), hint: t("s.closeToTrayHint") },
      ] },
      { title: t("s.startup"), items: [
        { t: "toggle", k: "autostart", label: t("s.autostart"), hint: t("s.autostartHint") },
      ] },
      { title: t("s.updates"), items: [
        { t: "toggle", k: "autoUpdate", label: t("s.autoUpdate"), hint: t("s.autoUpdateHint") },
        { t: "action", label: t("s.checkNow"), hint: updateStatus || (version ? t("s.installed", { v: version }) : ""), btn: t("s.check"), run: checkNow },
      ] },
      { title: t("s.privacy"), items: [
        { t: "toggle", k: "telemetry", label: t("s.telemetry"), hint: t("s.telemetryHint") },
      ] },
      { items: [{ t: "action", label: t("s.quitApp"), btn: t("s.quit"), danger: true, run: () => invoke("quit_app") }] },
    ],
  };

  const RESETTABLE = {
    notif: ["notifications", "sound", "notifyDone", "minTask", "notifyQuestion", "stickyQuestions", "skipWhenFocused"],
    look: ["theme", "compact", "showMessage", "showBg", "instanceNames"],
    widget: Object.keys(DEFAULTS).filter((k) => k.startsWith("widget") || k.startsWith("bar")),
    system: ["alwaysOnTop", "closeToTray", "autoUpdate"],
  };

  // ---------- rendering ----------

  const visible = (x) => !x.show || x.show();
  const fmt = (it, v) => (it.fmt ? it.fmt(v) : `${+(+v).toFixed(it.step < 1 ? 1 : 0)}${it.unit ? " " + it.unit : ""}`);
  let controls = []; // schema items indexed by data-id

  function control(it) {
    const id = controls.push(it) - 1;
    switch (it.t) {
      case "toggle":
        return `<label class="switch"><input type="checkbox" data-id="${id}" ${val(it.k) ? "checked" : ""}/><span></span></label>`;
      case "seg":
        return `<div class="seg" data-id="${id}">${it.opts.map(([v, l]) => `<button data-v="${v}" class="${v === String(val(it.k)) ? "on" : ""}">${esc(l)}</button>`).join("")}</div>`;
      case "range":
        return `<div class="range-wrap"><input class="range" type="range" min="${it.min}" max="${it.max}" step="${it.step}" value="${val(it.k)}" data-id="${id}"/><output>${fmt(it, val(it.k))}</output></div>`;
      case "action":
        return `<button class="btn ${it.primary ? "primary" : ""} ${it.danger ? "danger" : ""}" data-id="${id}">${esc(it.btn)}</button>`;
      case "text":
        return `<input class="text" type="text" data-id="${id}" value="${esc(it.value)}" placeholder="${esc(it.placeholder)}" maxlength="24" spellcheck="false"/>`;
      default:
        return "";
    }
  }
  const row = (it) =>
    `<div class="row ${it.t === "range" ? "row-range" : ""}"><div class="row-text"><div class="row-label">${esc(it.label)}</div>${it.hint ? `<div class="row-hint">${esc(it.hint)}</div>` : ""}</div>${control(it)}</div>`;

  function body() {
    controls = [];
    if (tab === "about") return about();
    const sections = SCHEMA[tab]().filter(visible).map((sec) => {
      if (sec.preview) return '<div class="preview"><div class="preview-stage" id="pvStage"><div class="pv-box" id="pvBox"><div class="pv" id="pv"></div></div><div class="pv-taskbar"></div></div><div class="preview-cap">${esc(t("s.preview"))}</div></div>';
      const rows = sec.items.filter(visible).map(row).join("");
      return `${sec.title ? `<div class="group-title">${esc(sec.title)}</div>` : '<div class="group-gap"></div>'}<div class="group">${rows}</div>`;
    });
    const reset = RESETTABLE[tab] ? `<button class="linkish" data-reset="1">${esc(t("settings.reset"))}</button>` : "";
    return sections.join("") + `<div class="sheet-foot">${reset}</div>`;
  }

  function about() {
    const icon = {
      star: '<svg viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1 6.2L12 17.3 6.5 20.2l1-6.2L3 9.6l6.2-.9z"/></svg>',
      heart: '<svg viewBox="0 0 24 24"><path d="M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10z"/></svg>',
      bug: '<svg viewBox="0 0 24 24"><path d="M8 8a4 4 0 0 1 8 0v6a4 4 0 0 1-8 0zM3 13h5M16 13h5M5 7l3 2M19 7l-3 2M5 19l3-2M19 19l-3-2"/></svg>',
    };
    return `<div class="about-hero">
        <div class="about-logo">${LOGO}</div>
        <div class="about-name">Claudock</div>
        <div class="about-meta">${version ? `${esc(t("about.version", { v: version }))} · ` : ""}${esc(t("about.openSource"))}</div>
        <div class="about-meta">${esc(t("about.by"))} <a data-l="author">Mathis Emaille</a></div>
      </div>
      <div class="group">
        <button class="about-btn" data-l="repo"><span class="ab-ico star">${icon.star}</span><span><b>${esc(t("about.star"))}</b><small>${esc(t("about.starHint"))}</small></span></button>
        <button class="about-btn" data-l="support"><span class="ab-ico heart">${icon.heart}</span><span><b>${esc(t("about.support"))}</b><small>${esc(t("about.supportHint"))}</small></span></button>
        <button class="about-btn" data-l="issues"><span class="ab-ico">${icon.bug}</span><span><b>${esc(t("about.issue"))}</b><small>${esc(t("about.issueHint"))}</small></span></button>
      </div>
      <div class="foot">${t("about.madeWith", { heart: '<span class="heart">♥</span>' })}<br/>${esc(t("about.notAffiliated"))}</div>`;
  }

  function paintPreview() {
    const pv = $("pv");
    if (!pv) return;
    const c = cfg;
    const w = isBar() ? c.widgetWidth : c.widgetCardWidth;
    const scale = Math.min(1, Math.max(60, $("pvStage").clientWidth - 32) / w);
    const light = c.widgetBg === "light" || (c.widgetBg === "auto" && document.documentElement.dataset.theme === "light");
    const rgb = { dark: "18,18,21", graphite: "39,39,46", black: "0,0,0", light: "255,255,255" }[c.widgetBg] || (light ? "255,255,255" : "18,18,21");
    const border = c.widgetBorder ? (light ? "rgba(0,0,0,.09)" : "rgba(255,255,255,.09)") : "transparent";
    pv.style.cssText = `width:${w}px;height:${c.widgetHeight}px;border-radius:${Math.min(c.widgetRadius, c.widgetHeight / 2)}px;font-size:${c.widgetFont}px;
      background:rgba(${rgb},${c.widgetOpacity});color:${light ? "#18181b" : "#ececef"};border:1px solid ${border};
      box-shadow:${c.widgetShadow ? "0 2px 10px rgba(0,0,0,.28)" : "none"};transform:scale(${scale});`;
    // The box takes the scaled size so flex centring is exact.
    $("pvBox").style.width = Math.round(w * scale) + "px";
    $("pvBox").style.height = Math.round(c.widgetHeight * scale) + "px";
    $("pvStage").style.height = Math.round(Math.max(64, c.widgetHeight * scale + 36)) + "px";

    const logo = c.widgetLogo ? LOGO.replace('class="logo"', 'class="pv-logo"') : "";
    const counts = '<span class="pv-counts"><span class="pv-c ask"><i></i>1</span><span class="pv-c busy"><i></i>2</span><span class="pv-c idle"><i></i>4</span></span>';
    if (!isBar()) {
      pv.innerHTML = logo + counts;
      return;
    }
    const parts = [logo];
    if (c.barCounts) parts.push(counts);
    if (c.barDots) parts.push('<span class="pv-sep"></span><span class="pv-dots"><i class="ask"></i><i class="busy"></i><i class="busy"></i><i class="idle"></i><i class="idle"></i><i class="idle"></i><i class="idle"></i></span>');
    if (c.barFocus) parts.push(`<span class="pv-sep"></span><span class="pv-focus"><b>${esc(t("s.previewTitle"))}</b>${c.barStatus ? `<em>${esc(t("w.running"))}</em>` : ""}<span class="pv-tm">4m12</span></span>`);
    pv.innerHTML = parts.join("");
  }

  function paint(keepScroll) {
    const sb = $("sheetBody");
    const y = keepScroll ? sb.scrollTop : 0;
    $("tabs").innerHTML = TABS.map((x) => `<button class="tab ${x.id === tab ? "on" : ""}" data-tab="${x.id}" title="${esc(t(x.label))}"><svg viewBox="0 0 24 24">${x.icon}</svg><span>${esc(t(x.label))}</span></button>`).join("");
    sb.innerHTML = body();
    paintPreview();
    sb.scrollTo({ top: y, behavior: "instant" });
  }

  // ---------- events ----------

  $("tabs").addEventListener("click", (e) => {
    const b = e.target.closest(".tab");
    if (!b) return;
    tab = b.dataset.tab;
    paint(false);
  });
  const sb = $("sheetBody");
  sb.addEventListener("change", (e) => {
    const it = controls[e.target.dataset.id];
    if (!it) return;
    if (it.t === "toggle") {
      setVal(it.k, e.target.checked);
      paint(true);
    } else if (it.t === "text") {
      it.set(e.target.value.trim());
    }
  });
  sb.addEventListener("input", (e) => {
    const it = controls[e.target.dataset.id];
    if (!it || it.t !== "range") return;
    const v = +e.target.value;
    e.target.nextElementSibling.textContent = fmt(it, v);
    setVal(it.k, v);
    if (it.live) it.live(v);
    paintPreview();
  });
  sb.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && e.target.matches("input.text")) e.target.blur();
  });
  sb.addEventListener("click", (e) => {
    const link = e.target.closest("[data-l]");
    if (link) return invoke("open_url", { url: LINKS[link.dataset.l] });
    if (e.target.closest("[data-reset]")) {
      const next = settings();
      RESETTABLE[tab].forEach((k) => (next[k] = DEFAULTS[k]));
      saveSettings(next);
      cfg = next;
      app.applySettings();
      paint(true);
      return app.toast(t("toast.tabReset"));
    }
    const seg = e.target.closest(".seg button");
    if (seg) {
      const it = controls[seg.parentElement.dataset.id];
      const v = seg.dataset.v;
      setVal(it.k, /^\d+(\.\d+)?$/.test(v) ? +v : v);
      return paint(true);
    }
    const btn = e.target.closest(".btn[data-id]");
    if (btn) controls[btn.dataset.id].run();
  });
  addEventListener("resize", paintPreview);

  async function open(which) {
    if (which) tab = which;
    cfg = settings();
    [ext.autostart, ext.telemetry, instances] = await Promise.all([
      invoke("get_autostart").catch(() => false),
      invoke("get_telemetry").catch(() => true),
      invoke("get_instances").catch(() => []),
    ]);
    version = version || (await T.app.getVersion().catch(() => ""));
    $("sheet").hidden = false;
    paint(false);
  }
  const close = () => ($("sheet").hidden = true);
  $("gear").onclick = () => ($("sheet").hidden ? open() : close());
  $("sheetClose").onclick = close;
  addEventListener("keydown", (e) => e.key === "Escape" && !$("sheet").hidden && close());
  addEventListener("storage", (e) => {
    if (e.key === "panel.cmd" && e.newValue) {
      const c = JSON.parse(e.newValue);
      if (c.cmd === "settings") open(c.tab);
    }
    if (e.key === "settings" && !$("sheet").hidden) {
      cfg = settings();
      paint(true);
    }
  });
})();
