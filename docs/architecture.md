# Architecture

Claudock is a [Tauri 2](https://tauri.app) app: a Rust backend and a plain HTML, CSS and
JavaScript interface with no build step.

## Where the data comes from

Claude Code writes, for every running session, a file `sessions/<pid>.json` in its config
directory (`~/.claude`, or the folder set by `CLAUDE_CONFIG_DIR`):

```json
{ "pid": 1284, "sessionId": "f0c4…", "cwd": "/home/me/app", "name": "app-d9",
  "kind": "interactive", "status": "busy", "waitingFor": null,
  "pidDomain": "linux:…", "procStart": "40173", "statusUpdatedAt": 1795953636408 }
```

- `status` is `busy` while Claude works, `idle` when it is done, `waiting` or `blocked` when it
  needs the user (question, permission, plan approval), `shell` while a shell command runs.
- `waitingFor` describes what Claude waits for: the question text, `approve plan`, or a generic
  `dialog open` / `input needed`.
- Files of exited processes are not removed, so liveness is checked separately.

The transcript `projects/<cwd with non-alphanumerics replaced by ->/<sessionId>.jsonl` gives the
session title (`ai-title` / `custom-title` entries, also used as the terminal tab title) and the
last assistant message.

## Backend (`src-tauri/src`)

| Module | Role |
|---|---|
| `discovery.rs` | Finds instances: every `~/.claude*` with a `sessions/` folder, natively and in each WSL distro. WSL folders are listed by the distro itself (`wsl.exe -d <distro> sh -c …` with `readlink -f`) so symlinks to `/mnt/c/...` resolve, then mapped to Windows paths. |
| `sessions.rs` | Reads the session files, keeps live ones (Windows pids through `sysinfo`, WSL pids through `\\wsl.localhost\<distro>\proc\<pid>\stat`, whose start time must match `procStart`), reads the transcript tail and builds the resume command. When two instances share a folder (symlink), the instance on the same side as the process wins. |
| `watcher.rs` | Background loop, once per second: scan, emit `sessions` to both windows and decide what deserves a notification. A turn counts as finished only when the session is back to `idle` with a new assistant answer and lasted the minimum duration; a question must stay for two seconds, and menus opened by the user are ignored. Nothing fires while the panel or the session's terminal is in front, and a notification is withdrawn once the user acts. Rediscovers instances every minute. |
| `notify.rs` | Windows toasts under the app's own AppUserModelID, registered in `HKCU\Software\Classes\AppUserModelId`, with embedded sounds played through `PlaySoundW`. Each toast is tagged with its session id, so a newer one replaces it and it can be removed from the notification center. Other systems use the notification plugin. |
| `focus.rs` | Brings a session's terminal to the front: UI Automation (PowerShell) finds the Windows Terminal tab whose title matches the session title and selects it, then `SetForegroundWindow`. Falls back to any window whose title matches. |
| `widget.rs` | Widget window: creation (async, since creating a window from a sync command deadlocks on Windows), atomic move and resize with `SetWindowPos`, window region (`SetWindowRgn`) that limits the visible and clickable part, and topmost re-assertion above the taskbar. |
| `stats.rs` | Lifetime statistics: scans every `projects/**/*.jsonl` of every instance, keeps per-file summaries (API calls deduplicated by message id, active time = gaps under 5 min) in `stats-cache.json` and rereads a transcript only from where it grew. Summaries of transcripts Claude Code has deleted (`cleanupPeriodDays`) are kept and still counted; a background scan refreshes them a minute after launch and every 6 h, so the stats page need not be opened. Each instance's `history.jsonl` (prompts with time, project and session, never cleaned up) dates the work and the sessions whose transcript was deleted before Claudock saw it. Sends hourly UTC buckets; the UI applies local time, periods, filters and API prices (`stats.js`). |
| `updater.rs` | Checks and installs signed updates from GitHub releases. |
| `telemetry.rs` | Opt-out usage ping (app, random install id, version, language). |
| `commands.rs`, `tray.rs` | Commands called by the interface, tray icon and menu. |

## Interface (`src`)

| File | Role |
|---|---|
| `common.js` | Shared helpers, settings defaults and storage. Both windows share `localStorage` and stay in sync through its `storage` event. |
| `main.js`, `style.css`, `index.html` | Panel: session list, filters, context menu, update banner. |
| `stats.js` | Stats sheet: sessions, active time, tokens, cost estimate at API prices per model, activity, weekday × hour heatmap, projects. |
| `settings.js` | Settings sheet built from a schema, with a live widget preview. |
| `widget.js`, `widget.css`, `widget.html` | Widget. Geometry is computed in physical pixels for the monitor it sits on (scale factor, work area), the window keeps the size of the open widget and never resizes on hover (a resize makes WebView2 show a stale frame). A window region shows the bar alone, or the bar and the detail panel while open; the animation itself only uses `clip-path`, `transform` and `opacity`. |

User settings live in `localStorage`. The backend receives the subset it acts on through
`set_settings`. The telemetry flag and install id are stored by the backend in
`telemetry.json` in the app config folder.
