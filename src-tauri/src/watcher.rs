//! Background loop: rescans sessions every second, pushes them to the UI and
//! decides when a session deserves a notification.
//!
//! The rules aim at "only when it matters":
//! - a session must have been seen before: nothing fires for sessions that were
//!   already there at launch or that just started;
//! - "finished" means a real turn ended: the session went back to `idle` with a
//!   new assistant answer, after at least the minimum task duration (the start
//!   of a session, a slash command or an interrupted prompt produce no answer);
//! - a question must stay on screen for a moment (permission prompts that are
//!   approved automatically never show up), and menus opened by the user
//!   (`dialog open`) are not questions;
//! - once the user acts (answers, sends a new prompt, closes the session), the
//!   notification is withdrawn.

use crate::discovery::{discover, Instance};
use crate::sessions::{Scanner, Session};
use crate::{notify, widget, AppState};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const POLL: Duration = Duration::from_secs(1);
/// New instances (a fresh `CLAUDE_CONFIG_DIR`) are picked up at this interval.
const REDISCOVER_EVERY: u32 = 60;
/// A question has to last this long before it is notified.
const QUESTION_DELAY: Duration = Duration::from_secs(2);
/// A session missing from a scan (file being rewritten) is kept this long.
const FORGET_AFTER: Duration = Duration::from_secs(10);
/// Minimum turn length (seconds) when the transcript cannot be read.
const NO_TRANSCRIPT_MIN: u64 = 45;

#[derive(Debug, PartialEq)]
pub enum Event {
    /// Index of the session in the scan.
    Question(usize),
    /// Index of the session and how long it worked.
    Finished(usize, u64),
    /// The user dealt with this session: withdraw its notifications.
    Clear(String),
}

/// What we remember of a session between two scans.
struct Track {
    session_id: String,
    status: String,
    waiting_for: Option<String>,
    last_message: Option<String>,
    /// Start of the current turn and the last answer before it.
    turn: Option<(Instant, Option<String>)>,
    waiting_since: Option<Instant>,
    question_sent: bool,
    seen_at: Instant,
    notified: bool,
}

impl Track {
    fn new(s: &Session, now: Instant) -> Self {
        Self {
            session_id: s.session_id.clone(),
            status: s.status.clone(),
            waiting_for: s.waiting_for.clone(),
            last_message: s.last_message.clone(),
            // Unknown history: a turn already running counts from now, against its current answer.
            turn: s.is_busy().then(|| (now, s.last_message.clone())),
            waiting_since: s.is_waiting().then_some(now),
            // Questions already on screen at launch are not notified.
            question_sent: s.is_waiting(),
            seen_at: now,
            notified: false,
        }
    }
}

/// Turns successive scans into notification events.
#[derive(Default)]
pub struct Tracker {
    tracks: HashMap<String, Track>,
}

impl Tracker {
    pub fn step(&mut self, sessions: &[Session], now: Instant, min_task: u64) -> Vec<Event> {
        let mut events = Vec::new();
        for (i, s) in sessions.iter().enumerate() {
            let Some(t) = self.tracks.get_mut(&s.key) else {
                self.tracks.insert(s.key.clone(), Track::new(s, now));
                continue;
            };
            t.seen_at = now;

            // A new prompt: the user is back on this session.
            if s.is_busy() && t.turn.is_none() {
                t.turn = Some((now, t.last_message.clone()));
                if t.notified {
                    events.push(Event::Clear(s.session_id.clone()));
                    t.notified = false;
                }
            }

            if s.is_waiting() {
                if t.waiting_since.is_none() || t.waiting_for != s.waiting_for {
                    t.waiting_since = Some(now);
                    t.question_sent = false;
                }
                let user_menu = s.waiting_for.as_deref() == Some("dialog open");
                let settled = t
                    .waiting_since
                    .is_some_and(|w| now.duration_since(w) >= QUESTION_DELAY);
                if !t.question_sent && !user_menu && settled {
                    t.question_sent = true;
                    t.notified = true;
                    events.push(Event::Question(i));
                }
            } else if t.waiting_since.take().is_some() && t.question_sent && t.notified {
                // Answered: the question is no longer relevant.
                events.push(Event::Clear(s.session_id.clone()));
                t.notified = false;
            }

            if s.status == "idle" {
                if let Some((start, before)) = t.turn.take() {
                    let secs = now.duration_since(start).as_secs();
                    let answered = match &s.last_message {
                        Some(m) => before.as_ref() != Some(m),
                        // No readable transcript: only trust long turns.
                        None => secs >= NO_TRANSCRIPT_MIN,
                    };
                    if answered && secs >= min_task {
                        t.notified = true;
                        events.push(Event::Finished(i, secs));
                    }
                }
            }

            t.status = s.status.clone();
            t.waiting_for = s.waiting_for.clone();
            t.last_message = s.last_message.clone();
        }

        // Sessions gone for good: withdraw what we showed for them.
        self.tracks.retain(|_, t| {
            let keep = now.duration_since(t.seen_at) < FORGET_AFTER;
            if !keep && t.notified {
                events.push(Event::Clear(t.session_id.clone()));
            }
            keep
        });
        events
    }
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut instances = refresh_instances(&app);
        let mut scanner = Scanner::new();
        let mut tracker = Tracker::default();
        let mut tick = 0u32;
        loop {
            tick += 1;
            if tick % REDISCOVER_EVERY == 0 {
                instances = refresh_instances(&app);
            }
            let sessions = scanner.scan(&instances);
            let min_task = app
                .state::<AppState>()
                .settings
                .lock()
                .unwrap()
                .min_task_secs;
            let events = tracker.step(&sessions, Instant::now(), min_task);
            if !events.is_empty() {
                deliver(&app, &sessions, events);
            }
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

/// Applies the user's settings to the events and shows what is left.
fn deliver(app: &AppHandle, sessions: &[Session], events: Vec<Event>) {
    let state = app.state::<AppState>();
    let cfg = state.settings.lock().unwrap().clone();
    let muted = state.muted.lock().unwrap().clone();
    let panel_focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    let foreground = notify::foreground_title();
    // Already looking at the panel or at the session's own terminal.
    let looking = |s: &Session| {
        cfg.skip_when_focused && (panel_focused || terminal_in_front(s, foreground.as_deref()))
    };
    let allowed = |s: &Session| cfg.notifications && !muted.contains(&s.session_id) && !looking(s);

    for e in events {
        match e {
            Event::Question(i) => {
                let s = &sessions[i];
                if cfg.notify_question && allowed(s) {
                    notify::question(app, s, &cfg);
                    let _ = app.emit("finished", &s.key);
                }
            }
            Event::Finished(i, secs) => {
                let s = &sessions[i];
                if cfg.notify_done && allowed(s) {
                    notify::finished(app, s, Some(secs), &cfg);
                    let _ = app.emit("finished", &s.key);
                }
            }
            Event::Clear(id) => notify::clear(&id),
        }
    }
}

/// Claude sets the terminal title to the session title, and Windows Terminal
/// uses the active tab's title as its window title.
fn terminal_in_front(s: &Session, foreground: Option<&str>) -> bool {
    let Some(title) = foreground else {
        return false;
    };
    [s.ai_title.as_deref(), Some(s.name.as_str())]
        .into_iter()
        .flatten()
        .any(|n| n.trim().chars().count() > 3 && title.contains(n.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(status: &str, msg: Option<&str>) -> Session {
        Session {
            key: "pro:abc".into(),
            session_id: "abc".into(),
            name: "demo".into(),
            status: status.into(),
            last_message: msg.map(Into::into),
            ..Default::default()
        }
    }

    fn waiting(what: &str) -> Session {
        Session {
            waiting_for: Some(what.into()),
            ..session("waiting", None)
        }
    }

    fn run(steps: &[(u64, Session)], min_task: u64) -> Vec<Event> {
        let t0 = Instant::now();
        let mut tracker = Tracker::default();
        steps
            .iter()
            .flat_map(|(at, s)| {
                tracker.step(
                    std::slice::from_ref(s),
                    t0 + Duration::from_secs(*at),
                    min_task,
                )
            })
            .collect()
    }

    #[test]
    fn a_new_session_starting_up_is_silent() {
        let steps = [
            (0, session("busy", None)),
            (3, session("busy", None)),
            (4, session("idle", None)),
        ];
        assert!(run(&steps, 0).is_empty());
    }

    #[test]
    fn a_turn_without_a_new_answer_is_silent() {
        let steps = [
            (0, session("idle", Some("old"))),
            (1, session("busy", Some("old"))),
            (30, session("idle", Some("old"))),
        ];
        assert!(run(&steps, 0).is_empty());
    }

    #[test]
    fn a_real_turn_is_notified() {
        let steps = [
            (0, session("idle", Some("old"))),
            (1, session("busy", Some("old"))),
            (40, session("idle", Some("new"))),
        ];
        assert_eq!(run(&steps, 10), vec![Event::Finished(0, 39)]);
    }

    #[test]
    fn short_turns_are_skipped() {
        let steps = [
            (0, session("idle", Some("old"))),
            (1, session("busy", Some("old"))),
            (5, session("idle", Some("new"))),
        ];
        assert!(run(&steps, 10).is_empty());
    }

    #[test]
    fn shell_is_not_the_end_of_a_turn() {
        let steps = [
            (0, session("idle", Some("old"))),
            (1, session("busy", Some("old"))),
            (30, session("shell", Some("new"))),
        ];
        assert!(run(&steps, 0).is_empty());
    }

    #[test]
    fn a_question_waits_a_moment_then_clears_once_answered() {
        let steps = [
            (0, session("busy", None)),
            (1, waiting("Run tests?")),
            (2, session("busy", None)), // approved at once: silent
            (5, waiting("Deploy?")),
            (8, waiting("Deploy?")),
            (9, session("busy", None)),
        ];
        assert_eq!(
            run(&steps, 0),
            vec![Event::Question(0), Event::Clear("abc".into())]
        );
    }

    #[test]
    fn user_menus_are_not_questions() {
        let steps = [
            (0, session("idle", None)),
            (1, waiting("dialog open")),
            (10, waiting("dialog open")),
        ];
        assert!(run(&steps, 0).is_empty());
    }

    #[test]
    fn a_new_prompt_withdraws_the_finished_notification() {
        let steps = [
            (0, session("idle", Some("a"))),
            (1, session("busy", Some("a"))),
            (20, session("idle", Some("b"))),
            (60, session("busy", Some("b"))),
        ];
        assert_eq!(
            run(&steps, 0),
            vec![Event::Finished(0, 19), Event::Clear("abc".into())]
        );
    }

    #[test]
    fn terminal_title_match() {
        let mut s = session("idle", None);
        s.ai_title = Some("Fix the login bug".into());
        assert!(terminal_in_front(&s, Some("✳ Fix the login bug")));
        assert!(!terminal_in_front(&s, Some("Visual Studio Code")));
        assert!(!terminal_in_front(&s, None));
    }
}
