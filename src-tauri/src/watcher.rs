//! Background loop: rescans sessions every second, pushes them to the UI and
//! sends a notification when a session finishes or starts waiting for the user.

use crate::discovery::{discover, Instance};
use crate::sessions::{Scanner, Session};
use crate::{notify, widget, AppState};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const POLL: Duration = Duration::from_secs(1);
/// New instances (a fresh `CLAUDE_CONFIG_DIR`) are picked up at this interval.
const REDISCOVER_EVERY: u32 = 60;

/// What we remember of a session between two scans.
struct Seen {
    status: String,
    waiting_for: Option<String>,
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut instances = refresh_instances(&app);
        let mut scanner = Scanner::new();
        let mut seen: HashMap<String, Seen> = HashMap::new();
        let mut busy_since: HashMap<String, Instant> = HashMap::new();
        let mut first = true;
        let mut tick = 0u32;
        loop {
            tick += 1;
            if tick % REDISCOVER_EVERY == 0 {
                instances = refresh_instances(&app);
            }
            let sessions = scanner.scan(&instances);
            let now = Instant::now();
            for s in sessions.iter().filter(|s| s.is_busy()) {
                busy_since.entry(s.key.clone()).or_insert(now);
            }
            if !first {
                notify_transitions(&app, &sessions, &seen, &mut busy_since, now);
            }
            first = false;
            busy_since.retain(|k, _| sessions.iter().any(|s| &s.key == k && s.is_busy()));
            seen = sessions
                .iter()
                .map(|s| {
                    (
                        s.key.clone(),
                        Seen {
                            status: s.status.clone(),
                            waiting_for: s.waiting_for.clone(),
                        },
                    )
                })
                .collect();
            *app.state::<AppState>().sessions.lock().unwrap() = sessions.clone();
            let _ = app.emit("sessions", sessions);
            widget::keep_on_top(&app);
            std::thread::sleep(POLL);
        }
    });
}

fn refresh_instances(app: &AppHandle) -> Vec<Instance> {
    let instances = discover();
    *app.state::<AppState>().instances.lock().unwrap() =
        instances.iter().map(Instance::info).collect();
    instances
}

fn notify_transitions(
    app: &AppHandle,
    sessions: &[Session],
    seen: &HashMap<String, Seen>,
    busy_since: &mut HashMap<String, Instant>,
    now: Instant,
) {
    let state = app.state::<AppState>();
    let cfg = state.settings.lock().unwrap().clone();
    let muted = state.muted.lock().unwrap().clone();
    let panel_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    let enabled = cfg.notifications && !(cfg.skip_when_focused && panel_focused);

    for s in sessions {
        let prev = seen.get(&s.key);
        let allowed = enabled && !muted.contains(&s.session_id);
        // Entered a "needs you" state, or moved on to another question.
        let new_question = s.is_waiting()
            && prev.map_or(true, |p| {
                !matches!(p.status.as_str(), "waiting" | "blocked")
                    || p.waiting_for != s.waiting_for
            });
        if new_question && allowed && cfg.notify_question {
            notify::question(app, s, &cfg);
            let _ = app.emit("finished", &s.key);
        }
        let finished = prev.is_some_and(|p| p.status == "busy") && !s.is_busy() && !s.is_waiting();
        if finished {
            let busy_secs = busy_since
                .remove(&s.key)
                .map(|t| now.duration_since(t).as_secs());
            if allowed && cfg.notify_done {
                notify::finished(app, s, busy_secs, &cfg);
                let _ = app.emit("finished", &s.key);
            }
        }
    }
}
