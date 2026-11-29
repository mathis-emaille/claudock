//! Commands called by the UI.

use crate::discovery::InstanceInfo;
use crate::i18n::{tr, Key};
use crate::sessions::Session;
use crate::{focus, notify, show_main, AppState, Settings};
use std::process::Command;
use std::time::Duration;
use tauri::{AppHandle, State};

fn find(state: &AppState, key: &str) -> Result<Session, String> {
    state
        .sessions
        .lock()
        .unwrap()
        .iter()
        .find(|s| s.key == key)
        .cloned()
        .ok_or_else(|| "session not found".into())
}

/// Starts a program without a console window and without waiting for it.
fn spawn_detached(mut cmd: Command) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn opener() -> Command {
    Command::new(if cfg!(windows) {
        "explorer.exe"
    } else {
        "xdg-open"
    })
}

#[tauri::command]
pub fn get_sessions(state: State<AppState>) -> Vec<Session> {
    state.sessions.lock().unwrap().clone()
}

#[tauri::command]
pub fn get_instances(state: State<AppState>) -> Vec<InstanceInfo> {
    state.instances.lock().unwrap().clone()
}

/// Brings the terminal hosting the session to the foreground. `false` if none was found.
#[tauri::command]
pub async fn focus_session(state: State<'_, AppState>, key: String) -> Result<bool, String> {
    let s = find(&state, &key)?;
    tauri::async_runtime::spawn_blocking(move || {
        focus::focus(s.ai_title.as_deref(), &s.name, s.folder())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_folder(state: State<AppState>, key: String) -> Result<(), String> {
    let s = find(&state, &key)?;
    let mut c = opener();
    c.arg(&s.win_cwd);
    spawn_detached(c)
}

#[tauri::command]
pub fn open_vscode(state: State<AppState>, key: String) -> Result<(), String> {
    let s = find(&state, &key)?;
    let mut c = if cfg!(windows) {
        let mut c = Command::new("cmd.exe");
        c.args(["/c", "code"]);
        c
    } else {
        Command::new("code")
    };
    match &s.distro {
        Some(d) if s.cwd.starts_with('/') => c.args(["--remote", &format!("wsl+{d}"), &s.cwd]),
        _ => c.arg(&s.win_cwd),
    };
    spawn_detached(c)
}

#[tauri::command]
pub fn set_muted(state: State<AppState>, ids: Vec<String>) {
    *state.muted.lock().unwrap() = ids.into_iter().collect();
}

#[tauri::command]
pub fn set_settings(app: AppHandle, state: State<AppState>, settings: Settings) {
    let language_changed = state.settings.lock().unwrap().language != settings.language;
    if language_changed {
        crate::tray::relabel(&app, &settings.language);
    }
    *state.settings.lock().unwrap() = settings;
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("only https links can be opened".into());
    }
    let mut c = opener();
    c.arg(url);
    spawn_detached(c)
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn show_panel(app: AppHandle) {
    show_main(&app);
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// Sends a sample "finished" notification, then a sample question a few seconds later.
#[tauri::command]
pub fn test_notification(app: AppHandle, state: State<AppState>) {
    let cfg = state.settings.lock().unwrap().clone();
    // Use a real instance label so the sample shows the user's own naming.
    let instance = state
        .instances
        .lock()
        .unwrap()
        .first()
        .map(|i| i.label.clone())
        .unwrap_or_else(|| "claude".into());
    let done = Session {
        instance,
        cwd: "/home/me/my-app".into(),
        name: "my-app".into(),
        status: "idle".into(),
        last_message: Some(tr(&cfg.language, Key::SampleAnswer).into()),
        ..Default::default()
    };
    notify::finished(&app, &done, Some(194), &cfg);
    let question = Session {
        status: "waiting".into(),
        waiting_for: Some(tr(&cfg.language, Key::SampleQuestion).into()),
        ..done
    };
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(4));
        notify::question(&app, &question, &cfg);
    });
}
