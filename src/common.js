// Shared by the panel (index.html) and the widget (widget.html).
// Both pages run on the same origin, so localStorage is shared and its
// "storage" event keeps them in sync.

const T = window.__TAURI__;
const { invoke } = T.core;
const { listen } = T.event;
const $ = (id) => document.getElementById(id);

const store = {
  get(key, fallback) {
    try {
      const v = localStorage.getItem(key);
      return v === null ? fallback : JSON.parse(v);
    } catch {
      return fallback;
    }
  },
  set(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      /* storage unavailable: settings just won't persist */
    }
  },
};

const DEFAULTS = {
  language: "auto",
  // notifications
  notifications: true, sound: true, notifyDone: true, notifyQuestion: true,
  stickyQuestions: false, skipWhenFocused: true, minTask: 10,
  // panel
  theme: "system", compact: false, showMessage: true, showBg: true, alwaysOnTop: false,
  instanceNames: {},
  // system
  closeToTray: true, autoUpdate: true,
  // widget
  widgetOnStart: true, widgetMode: "bar", widgetHover: true, widgetDir: "auto",
  widgetWidth: 420, widgetCardWidth: 280, widgetHeight: 32, widgetRadius: 9, widgetFont: 12,
  widgetBg: "auto", widgetBorder: true, widgetShadow: true, widgetLogo: true,
  barCounts: true, barDots: true, barFocus: true, barStatus: true,
  widgetTaskbarPos: 2, widgetDetailMsg: true, widgetOpacity: 0.92, widgetMax: 6,
  widgetDetailMax: 360, widgetIdle: true,
};

const settings = () => ({ ...DEFAULTS, ...store.get("settings", {}) });

/**
 * Saved settings keep every key, so a default that changes for everyone needs
 * a migration. Bump SETTINGS_VERSION and add a step below.
 */
const SETTINGS_VERSION = 2;
(function migrateSettings() {
  const saved = store.get("settings", null);
  const from = saved ? store.get("settingsVersion", 1) : SETTINGS_VERSION;
  if (saved && from < 2) {
    // 0.1.2: quieter notifications, and the widget comes back if it was open.
    store.set("widgetOpen", !!saved.widgetOnStart);
    store.set("settings", { ...saved, stickyQuestions: false, skipWhenFocused: true, widgetOnStart: true });
  }
  if (from !== SETTINGS_VERSION) store.set("settingsVersion", SETTINGS_VERSION);
})();
const saveSettings = (s) => store.set("settings", s);
/** Per-session preferences keyed by session id: { alias, pinned, muted, hidden }. */
const prefs = () => store.get("prefs", {});

const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const clamp = (v, min, max) => Math.max(min, Math.min(max, v));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------- localization ----------

/** Filled by the files in i18n/, loaded right after this one. */
const I18N = {};
const LANGUAGES = [["en", "English"], ["fr", "Français"], ["es", "Español"], ["de", "Deutsch"], ["pt-BR", "Português (Brasil)"], ["zh-CN", "简体中文"]];
let currentLang = null;

/** The interface language: the user's choice, or the first supported system language. */
function resolveLanguage(choice = settings().language) {
  if (choice && choice !== "auto" && I18N[choice]) return choice;
  for (const l of navigator.languages || [navigator.language || "en"]) {
    const low = l.toLowerCase();
    if (low.startsWith("zh")) return "zh-CN";
    if (low.startsWith("pt")) return "pt-BR";
    if (I18N[low.slice(0, 2)]) return low.slice(0, 2);
  }
  return "en";
}
const lang = () => (currentLang ||= resolveLanguage());
/** Re-reads the language setting (call after it changes). */
function refreshLanguage() {
  currentLang = null;
  document.documentElement.lang = lang();
  translateDom();
}

/** Translated string for `key`, with `{name}` placeholders filled from `vars`. Falls back to English. */
function t(key, vars) {
  const s = I18N[lang()]?.[key] ?? I18N.en?.[key] ?? key;
  return vars ? s.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? vars[k] : m)) : s;
}

/** Fills `data-i18n` (text) and `data-i18n-title` (tooltip) elements. */
function translateDom(root = document) {
  root.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));
  root.querySelectorAll("[data-i18n-title]").forEach((el) => (el.title = t(el.dataset.i18nTitle)));
}

/** Relative time: "42s", "3min" ("3m12" when `precise`), "1h05", "2d". */
function ago(ms, precise = false) {
  if (!ms) return "";
  const s = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  if (m < 60) return precise ? `${m}m${String(s % 60).padStart(2, "0")}` : `${m}min`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h${String(m % 60).padStart(2, "0")}`;
  return `${Math.floor(h / 24)}${t("unit.day")}`;
}

const isWaiting = (s) => s.status === "waiting" || s.status === "blocked";
/** `waitingFor` values that carry no detail worth showing. */
const meaningful = (w) => !!w && !/^(dialog open|input needed)$/.test(w);
const titleOf = (s, p = prefs()) => (p[s.sessionId] || {}).alias || s.aiTitle || s.name;
const instanceName = (label, cfg = settings()) => (cfg.instanceNames || {})[label] || label;

const LOGO = '<svg viewBox="0 0 24 24" class="logo" aria-hidden="true"><g stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M12 3v5M12 16v5M3 12h5M16 12h5M5.6 5.6l3.5 3.5M14.9 14.9l3.5 3.5M5.6 18.4l3.5-3.5M14.9 9.1l3.5-3.5"/></g></svg>';

/** Fills the relative times under `root`: `[data-t]`, and precise `[data-tp]`. */
function fillTimes(root = document) {
  root.querySelectorAll("[data-t]").forEach((el) => (el.textContent = ago(+el.dataset.t)));
  root.querySelectorAll("[data-tp]").forEach((el) => (el.textContent = ago(+el.dataset.tp, true)));
}
/** Refreshes every relative time once per second. */
function tickTimestamps() {
  setInterval(fillTimes, 1000);
}
