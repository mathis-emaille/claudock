// Stats sheet: lifetime usage read from the transcripts of every instance.
// The backend sends hourly buckets (UTC epoch hours); periods, local time,
// prices and filters are applied here.
(() => {
  const HOUR = 3600 * 1000;
  const DAY = 24 * HOUR;

  /**
   * Public API prices in $ per million tokens: [pattern, input, output, cache read].
   * Cache writes cost 1.25x input (5 min) and 2x input (1 h). First match wins.
   * "-fast" models (fast mode) cost twice the standard rate.
   */
  const PRICES = [
    [/(fable|mythos)-5-2/, 8, 40, 0.2],
    [/(fable|mythos)-5/, 10, 50, 1],
    [/opus-5-5/, 4, 20, 0.2],
    [/opus-5/, 5, 25, 0.5],
    [/opus-4-[5-9]/, 5, 25, 0.5],
    [/opus-4|opus-3/, 15, 75, 1.5],
    [/sonnet-5-5/, 2, 10, 0.1],
    [/sonnet-5/, 2, 10, 0.2],
    [/sonnet/, 3, 15, 0.3],
    [/haiku-5-5/, 0.1, 0.5, 0.01],
    [/haiku-4/, 1, 5, 0.1],
    [/haiku-3-5|3-5-haiku/, 0.8, 4, 0.08],
    [/haiku/, 0.25, 1.25, 0.03],
  ];
  function priceOf(model) {
    const p = PRICES.find(([re]) => re.test(model));
    if (!p) return null;
    const k = /-fast$/.test(model) ? 2 : 1;
    return { in: p[1] * k, out: p[2] * k, read: p[3] * k };
  }
  const costOf = (model, r) => {
    const p = priceOf(model);
    if (!p) return null;
    return (r.i * p.in + r.o * p.out + r.c5 * p.in * 1.25 + r.c1 * p.in * 2 + r.cr * p.read) / 1e6;
  };
  /** `claude-opus-5-5` -> `Opus 5.5`, `claude-3-5-haiku-x` -> `Haiku 3.5`. */
  function modelName(m) {
    const fast = /-fast$/.test(m);
    const s = m.replace(/^claude-/, "").replace(/-fast$/, "").replace(/-\d{8}$/, "");
    const fam = s.match(/[a-z]+/)?.[0] || s;
    const ver = s.replace(fam, "").split("-").filter(Boolean).join(".");
    return `${fam[0].toUpperCase()}${fam.slice(1)}${ver ? " " + ver : ""}${fast ? " · fast" : ""}`;
  }

  // ---------- formatting ----------

  const nf = (d = 0) => new Intl.NumberFormat(lang(), { maximumFractionDigits: d, minimumFractionDigits: d });
  function compact(n) {
    return new Intl.NumberFormat(lang(), { notation: "compact", maximumFractionDigits: n < 1e4 ? 0 : 1 }).format(n);
  }
  const money = (v) => "$" + nf(v < 10 ? 2 : 0).format(v);
  function duration(ms) {
    const m = Math.round(ms / 60000);
    if (m < 60) return `${m} min`;
    const h = Math.floor(m / 60);
    return h < 100 ? `${h} h ${String(m % 60).padStart(2, "0")}` : `${nf().format(h)} h`;
  }
  const dayName = (d, style = "short") => new Intl.DateTimeFormat(lang(), { weekday: style }).format(new Date(2024, 0, 1 + d)); // d = 0 is Monday: 2024-01-01 was one
  const dateLabel = (ts, opts) => new Intl.DateTimeFormat(lang(), opts).format(new Date(ts));
  const shortPath = (p) => p.replace(/[\\/]+$/, "").split(/[\\/]/).slice(-2).join("/");

  // ---------- state ----------

  let data = null; // { profiles, projects, models, usage, active, sessions, prompts, files }
  let loading = false;
  let period = store.get("stats.period", "30");
  let profile = "all";

  async function load() {
    if (loading) return;
    loading = true;
    paint();
    try {
      data = await invoke("get_stats");
    } catch {
      data = data || { profiles: [], projects: [], models: [], usage: [], active: [], sessions: [], prompts: [], files: 0 };
    }
    loading = false;
    paint();
  }

  /** Everything the sheet shows, for the chosen period and profile. */
  function summarize() {
    const now = Date.now();
    const start = period === "all" ? 0 : (() => {
      const d = new Date();
      d.setHours(0, 0, 0, 0);
      return d.getTime() - (+period - 1) * DAY;
    })();
    const pi = profile === "all" ? -1 : data.profiles.indexOf(profile);
    const keep = (p, h) => (pi < 0 || p === pi) && h * HOUR >= start;

    const s = { calls: 0, tokens: 0, cost: 0, unpriced: 0, active: 0, sessions: 0, timedSessions: 0, prompts: 0, firstActive: null, models: {}, projects: {}, days: {}, heat: Array.from({ length: 7 }, () => Array(24).fill(0)), hours: Array(24).fill(0), start, now };
    const project = (i) => (s.projects[i] ||= { active: 0, cost: 0, sessions: 0 });
    const dayKey = (ts) => { const d = new Date(ts); d.setHours(0, 0, 0, 0); return d.getTime(); };
    const day = (h) => (s.days[dayKey(h * HOUR)] ||= { active: 0, cost: 0, prompts: 0 });

    for (const [p, proj, h, m, calls, i, o, c5, c1, cr] of data.usage) {
      if (!keep(p, h)) continue;
      const name = data.models[m];
      const cost = costOf(name, { i, o, c5, c1, cr });
      const tokens = i + o + c5 + c1 + cr;
      const row = (s.models[name] ||= { calls: 0, tokens: 0, out: 0, cost: 0, priced: cost !== null });
      row.calls += calls; row.tokens += tokens; row.out += o; row.cost += cost || 0;
      s.calls += calls; s.tokens += tokens;
      if (cost === null) s.unpriced += calls;
      else { s.cost += cost; project(proj).cost += cost; day(h).cost += cost; }
    }
    for (const [p, proj, h, ms] of data.active) {
      if (!keep(p, h)) continue;
      s.active += ms;
      s.firstActive = Math.min(s.firstActive ?? Infinity, h * HOUR);
      project(proj).active += ms;
      day(h).active += ms;
    }
    // Prompts are the only measure that covers the whole history.
    for (const [p, proj, h, n] of data.prompts || []) {
      if (!keep(p, h)) continue;
      const d = new Date(h * HOUR);
      s.prompts += n;
      s.heat[(d.getDay() + 6) % 7][d.getHours()] += n;
      s.hours[d.getHours()] += n;
      project(proj).prompts = (project(proj).prompts || 0) + n;
      day(h).prompts += n;
    }
    for (const [p, proj, h, ms] of data.sessions) {
      if (!keep(p, h)) continue;
      s.sessions++;
      if (ms) s.timedSessions++;
      project(proj).sessions++;
    }
    const activeDays = Object.keys(s.days).filter((d) => s.days[d].active > 0 || s.days[d].prompts > 0).map(Number).sort((a, b) => a - b);
    s.activeDays = activeDays.length;
    // Longest run of consecutive active days, and the current one.
    let best = 0, run = 0, prev = null;
    for (const d of activeDays) {
      run = prev !== null && Math.round((d - prev) / DAY) === 1 ? run + 1 : 1;
      best = Math.max(best, run);
      prev = d;
    }
    s.streak = best;
    s.first = activeDays[0] || null;
    return s;
  }

  // ---------- rendering ----------

  function tile(label, value, sub) {
    return `<div class="st-tile"><div class="st-label">${esc(label)}</div><div class="st-value">${esc(value)}</div>${sub ? `<div class="st-sub">${esc(sub)}</div>` : ""}</div>`;
  }

  /** Prompts per day, or per week when the period is long. */
  function timeline(s) {
    const first = s.start || s.first || s.now;
    const spanDays = Math.max(1, Math.ceil((s.now - first) / DAY));
    const step = spanDays > 120 ? 7 : 1;
    const buckets = [];
    const d0 = new Date(first);
    d0.setHours(0, 0, 0, 0);
    for (let t = d0.getTime(); t <= s.now; t += step * DAY) buckets.push({ t, active: 0, cost: 0, prompts: 0 });
    for (const [d, v] of Object.entries(s.days)) {
      const i = Math.floor((+d - d0.getTime()) / (step * DAY));
      if (buckets[i]) { buckets[i].active += v.active; buckets[i].cost += v.cost; buckets[i].prompts += v.prompts; }
    }
    const max = Math.max(1, ...buckets.map((b) => b.prompts));
    const fmt = { day: "numeric", month: "short" };
    const bars = buckets.map((b) => {
      const label = step === 7 ? t("st.weekOf", { d: dateLabel(b.t, fmt) }) : dateLabel(b.t, { weekday: "short", ...fmt });
      const detail = [t("st.prompts", { n: nf().format(b.prompts) }), b.active ? duration(b.active) : "", b.cost ? money(b.cost) : ""].filter(Boolean).join(" · ");
      return `<div class="st-bar" title="${esc(`${label}\n${detail}`)}"><i style="height:${(b.prompts / max) * 100}%"></i></div>`;
    }).join("");
    return `<div class="st-chart"><div class="st-bars">${bars}</div>
      <div class="st-axis"><span>${esc(dateLabel(buckets[0].t, fmt))}</span><span>${esc(t(step === 7 ? "st.promptsPerWeek" : "st.promptsPerDay"))}</span><span>${esc(dateLabel(s.now, fmt))}</span></div></div>`;
  }

  function heatmap(s) {
    const max = Math.max(1, ...s.heat.flat());
    const rows = s.heat.map((row, d) =>
      `<span class="st-hm-day">${esc(dayName(d))}</span>` +
      row.map((ms, h) => {
        const a = ms ? 0.12 + 0.88 * Math.sqrt(ms / max) : 0;
        return `<i style="--a:${a.toFixed(3)}" title="${esc(`${dayName(d, "long")} ${h}h–${h + 1}h\n${t("st.prompts", { n: nf().format(ms) })}`)}"></i>`;
      }).join("")).join("");
    const ticks = [0, 6, 12, 18].map((h) => `<span style="grid-column:${h + 2}">${h}h</span>`).join("");
    return `<div class="st-hm">${rows}<span></span>${ticks}</div>`;
  }

  function highlights(s) {
    if (!s.prompts) return "";
    const topHour = s.hours.indexOf(Math.max(...s.hours));
    const days = s.heat.map((r) => r.reduce((a, b) => a + b, 0));
    const topDay = days.indexOf(Math.max(...days));
    const night = s.hours.slice(0, 6).reduce((a, b) => a + b, 0) + s.hours.slice(22).reduce((a, b) => a + b, 0);
    const items = [
      [t("st.peakHour"), `${topHour}h – ${topHour + 1}h`],
      [t("st.peakDay"), dayName(topDay, "long")],
      [t("st.promptsPerDay2"), nf().format(Math.round(s.prompts / Math.max(1, s.activeDays)))],
      [t("st.streak"), t("st.days", { n: s.streak })],
      [t("st.night"), `${Math.round((night / s.prompts) * 100)} %`],
      [t("st.perSession"), s.timedSessions ? duration(s.active / s.timedSessions) : "–"],
    ];
    return `<div class="st-facts">${items.map(([k, v]) => `<div><span>${esc(k)}</span><b>${esc(v)}</b></div>`).join("")}</div>`;
  }

  function models(s) {
    const list = Object.entries(s.models).sort((a, b) => b[1].cost - a[1].cost || b[1].tokens - a[1].tokens);
    if (!list.length) return "";
    const max = Math.max(1e-9, ...list.map(([, r]) => r.cost));
    return list.map(([m, r]) => `
      <div class="st-row" title="${esc(m)}">
        <div class="st-row-head"><b>${esc(modelName(m))}</b><span>${esc(r.priced ? money(r.cost) : t("st.noPrice"))}</span></div>
        <div class="st-meter"><i style="width:${(r.cost / max) * 100}%"></i></div>
        <div class="st-row-sub">${esc(t("st.modelLine", { calls: compact(r.calls), tokens: compact(r.tokens), out: compact(r.out) }))}</div>
      </div>`).join("");
  }

  function projects(s) {
    const list = Object.entries(s.projects).filter(([, r]) => r.active || r.cost || r.prompts).sort((a, b) => b[1].active - a[1].active || (b[1].prompts || 0) - (a[1].prompts || 0)).slice(0, 8);
    if (!list.length) return "";
    const max = Math.max(1, ...list.map(([, r]) => r.active));
    return list.map(([i, r]) => {
      const path = data.projects[i] || "?";
      return `
      <div class="st-row" title="${esc(path)}">
        <div class="st-row-head"><b>${esc(shortPath(path))}</b><span>${esc(r.active ? duration(r.active) : "–")}</span></div>
        <div class="st-meter"><i style="width:${(r.active / max) * 100}%"></i></div>
        <div class="st-row-sub">${esc(t("st.projectLine", { n: r.sessions, cost: money(r.cost) }))} · ${esc(t("st.prompts", { n: nf().format(r.prompts || 0) }))}</div>
      </div>`;
    }).join("");
  }

  function filters() {
    const periods = [["7", t("st.p7")], ["30", t("st.p30")], ["90", t("st.p90")], ["365", t("st.p365")], ["all", t("st.pAll")]];
    let html = `<div class="seg st-period">${periods.map(([v, l]) => `<button data-period="${v}" class="${v === period ? "on" : ""}">${esc(l)}</button>`).join("")}</div>`;
    // Several Claude config folders: optional filter, kept discreet.
    if (data && data.profiles.length > 1) {
      if (profile !== "all" && !data.profiles.includes(profile)) profile = "all";
      html += `<select class="text st-profile" title="${esc(t("st.profile"))}">${["all", ...data.profiles].map((p) =>
        `<option value="${esc(p)}" ${p === profile ? "selected" : ""}>${esc(p === "all" ? t("st.allProfiles") : instanceName(p))}</option>`).join("")}</select>`;
    }
    return `<div class="st-filters">${html}<button class="ctl st-refresh ${loading ? "spin" : ""}" title="${esc(t("st.refresh"))}"><svg viewBox="0 0 24 24"><path d="M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6"/></svg></button></div>`;
  }

  function paint() {
    const body = $("statsBody");
    if (!body || $("stats").hidden) return;
    const top = body.scrollTop;
    if (!data) {
      body.innerHTML = filters() + `<div class="st-empty">${esc(t("st.loading"))}</div>`;
      return;
    }
    const s = summarize();
    if (!s.calls && !s.active && !s.prompts) {
      body.innerHTML = filters() + `<div class="st-empty">${esc(t(loading ? "st.loading" : "st.empty"))}</div>`;
      return;
    }
    // Prompts go back further than transcripts: say from when time and cost are known.
    const firstPrompt = Math.min(...Object.keys(s.days).filter((d) => s.days[d].prompts).map(Number));
    const partial = s.firstActive && firstPrompt < s.firstActive - DAY;
    const group = (title, html, extra = "") => (html ? `<div class="group-title">${esc(title)}${extra}</div><div class="group st-group">${html}</div>` : "");
    body.innerHTML = `
      ${filters()}
      <div class="st-tiles">
        ${tile(t("st.sessions"), nf().format(s.sessions), t("st.prompts", { n: compact(s.prompts) }) + " · " + t("st.activeDays", { n: s.activeDays }))}
        ${tile(t("st.activeTime"), duration(s.active), partial ? t("st.since", { d: dateLabel(s.firstActive, { day: "numeric", month: "short", year: "numeric" }) }) : t("st.activeHint"))}
        ${tile(t("st.tokens"), compact(s.tokens), t("st.calls", { n: compact(s.calls) }))}
        ${tile(t("st.cost"), money(s.cost), t("st.costHint"))}
      </div>
      ${group(t("st.activity"), timeline(s))}
      ${group(t("st.rhythm"), heatmap(s) + highlights(s))}
      ${group(t("st.models"), models(s))}
      ${group(t("st.projects"), projects(s))}
      <p class="st-note">${esc(t("st.note"))}${partial ? " " + esc(t("st.partial")) : ""}${s.unpriced ? " " + esc(t("st.unpriced", { n: compact(s.unpriced) })) : ""}</p>`;
    body.scrollTop = top;
  }

  // ---------- events ----------

  $("statsBody").addEventListener("click", (e) => {
    const b = e.target.closest("[data-period]");
    if (b) {
      period = b.dataset.period;
      store.set("stats.period", period);
      return paint();
    }
    if (e.target.closest(".st-refresh")) load();
  });
  $("statsBody").addEventListener("change", (e) => {
    if (e.target.classList.contains("st-profile")) {
      profile = e.target.value;
      paint();
    }
  });

  const open = () => {
    $("sheet").hidden = true;
    $("stats").hidden = false;
    paint();
    load();
  };
  const close = () => ($("stats").hidden = true);
  $("statsBtn").onclick = () => ($("stats").hidden ? open() : close());
  $("statsClose").onclick = close;
  $("gear").addEventListener("click", close);
  addEventListener("keydown", (e) => e.key === "Escape" && !$("stats").hidden && close());
  addEventListener("storage", (e) => e.key === "settings" && paint());
})();
