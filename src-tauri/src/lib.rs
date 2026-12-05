//! Claudock: a tray app that lists the Claude Code sessions running on the
//! machine (every instance, Windows and WSL) and notifies when one finishes or
//! stops to ask something.

mod commands;
mod discovery;
mod focus;
mod i18n;
mod notify;
mod sessions;
mod stats;
mod telemetry;
mod tray;
mod updater;
mod watcher;
mod widget;

use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use tauri::{Manager, WindowEvent};

/// Settings the backend acts on. The UI owns the full set and pushes this subset.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub notifications: bool,
    pub sound: bool,
    pub notify_done: bool,
    pub notify_question: bool,
    pub sticky_questions: bool,
    /// No notification while the panel or the session's terminal is in front.
    pub skip_when_focused: bool,
    /// Turns shorter than this (seconds) end without a "finished" notification.
    pub min_task_secs: u64,
    pub close_to_tray: bool,
    /// Display names chosen by the user for instance labels.
    pub instance_names: HashMap<String, String>,
    /// Resolved interface language code (`en`, `fr`, `es`, `de`, `pt-BR`, `zh-CN`).
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            notifications: true,
            sound: true,
            notify_done: true,
            notify_question: true,
            sticky_questions: false,
            skip_when_focused: true,
            min_task_secs: 10,
            close_to_tray: true,
            instance_names: HashMap::new(),
            language: "en".into(),
        }
    }
}

impl Settings {
    pub fn instance_name<'a>(&'a self, label: &'a str) -> &'a str {
        self.instance_names
            .get(label)
            .map(String::as_str)
            .filter(|n| !n.is_empty())
            .unwrap_or(label)
    }
}

#[derive(Default)]
pub struct AppState {
    pub sessions: Mutex<Vec<sessions::Session>>,
    pub instances: Mutex<Vec<discovery::InstanceInfo>>,
    pub settings: Mutex<Settings>,
    /// Session ids whose notifications are muted.
    pub muted: Mutex<HashSet<String>>,
}

pub(crate) fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .manage(AppState::default())
        .manage(updater::Pending::default())
        .manage(stats::StatsState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_sessions,
            commands::get_instances,
            commands::focus_session,
            commands::open_folder,
            commands::open_vscode,
            commands::set_muted,
            commands::set_settings,
            commands::open_url,
            commands::get_autostart,
            commands::set_autostart,
            commands::show_panel,
            commands::quit_app,
            commands::test_notification,
            stats::get_stats,
            telemetry::get_telemetry,
            telemetry::set_telemetry,
            updater::check_update,
            updater::install_update,
            widget::toggle_widget,
            widget::widget_bounds,
            widget::widget_region,
        ])
        .setup(|app| {
            notify::init(app.handle());
            if std::env::args().any(|a| a == "--minimized") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            tray::build(app)?;
            app.manage(telemetry::Telemetry::load(app.handle()));
            telemetry::spawn(app.handle().clone());
            watcher::spawn(app.handle().clone());
            stats::spawn_background(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = e {
                if w.state::<AppState>().settings.lock().unwrap().close_to_tray {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    w.app_handle().exit(0);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Claudock");
}
