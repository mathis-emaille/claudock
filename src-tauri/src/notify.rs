//! "Session finished" and "Claude needs you" notifications.
//!
//! On Windows: native toasts under our own AppUserModelID (so they show the
//! Claudock name and icon instead of PowerShell's), silent, with an embedded
//! sound played by the app. Elsewhere: the Tauri notification plugin.

use crate::i18n::{tr, tr_name, Key};
use crate::sessions::Session;
use crate::Settings;
use tauri::AppHandle;

pub const APP_ID: &str = "com.mathis-emaille.claudock";
static DONE_SOUND: &[u8] = include_bytes!("../assets/done.wav");
static QUESTION_SOUND: &[u8] = include_bytes!("../assets/question.wav");

fn format_duration(s: u64) -> String {
    match s {
        0..=59 => format!("{s} s"),
        60..=3599 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min", s / 3600, (s % 3600) / 60),
    }
}

fn meta_line(s: &Session, cfg: &Settings) -> String {
    format!("{}  ·  {}", cfg.instance_name(&s.instance), s.folder())
}

pub fn finished(app: &AppHandle, s: &Session, busy_secs: Option<u64>, cfg: &Settings) {
    let lang = cfg.language.as_str();
    let title = tr_name(lang, Key::Finished, &s.name);
    let body = s
        .last_message
        .clone()
        .unwrap_or_else(|| tr(lang, Key::FinishedBody).into());
    let mut meta = meta_line(s, cfg);
    if let Some(d) = busy_secs {
        meta.push_str(&format!("  ·  {}", format_duration(d)));
    }
    play(DONE_SOUND, cfg.sound);
    send(app, &title, &body, &meta, false, lang);
}

pub fn question(app: &AppHandle, s: &Session, cfg: &Settings) {
    let lang = cfg.language.as_str();
    let what = s.waiting_for.clone().unwrap_or_default();
    let (title, body) = match what.as_str() {
        "approve plan" => (
            tr_name(lang, Key::PlanApproval, &s.name),
            tr(lang, Key::PlanApprovalBody).to_string(),
        ),
        "" | "dialog open" | "input needed" => (
            tr_name(lang, Key::WaitingAnswer, &s.name),
            tr(lang, Key::WaitingAnswerBody).to_string(),
        ),
        _ if s.status == "blocked" => (tr_name(lang, Key::Permission, &s.name), what),
        _ => (tr_name(lang, Key::Question, &s.name), what),
    };
    play(QUESTION_SOUND, cfg.sound);
    send(
        app,
        &title,
        &body,
        &meta_line(s, cfg),
        cfg.sticky_questions,
        lang,
    );
}

fn send(app: &AppHandle, title: &str, body: &str, meta: &str, sticky: bool, lang: &str) {
    #[cfg(windows)]
    win::show(app, title, body, meta, sticky, tr(lang, Key::ShowPanel));
    #[cfg(not(windows))]
    {
        use tauri_plugin_notification::NotificationExt;
        let _ = (sticky, lang);
        let _ = app
            .notification()
            .builder()
            .title(title)
            .body(format!("{body}\n{meta}"))
            .show();
    }
}

fn play(sound: &'static [u8], enabled: bool) {
    #[cfg(windows)]
    if enabled {
        win::play(sound);
    }
    let _ = (sound, enabled);
}

pub fn init(app: &AppHandle) {
    #[cfg(windows)]
    win::init(app);
    let _ = app;
}

#[cfg(windows)]
mod win {
    use super::APP_ID;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use tauri::{AppHandle, Manager};

    static ICON: OnceLock<PathBuf> = OnceLock::new();

    /// Registers our AppUserModelID (display name + icon) for this user.
    pub fn init(app: &AppHandle) {
        let dir = app
            .path()
            .app_local_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir());
        let _ = std::fs::create_dir_all(&dir);
        let icon = dir.join("notification-icon.png");
        let _ = std::fs::write(&icon, include_bytes!("../icons/128x128@2x.png"));

        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(format!(r"Software\Classes\AppUserModelId\{APP_ID}"))
        {
            let _ = key.set_value("DisplayName", &"Claudock");
            let _ = key.set_value("IconUri", &icon.to_string_lossy().to_string());
            let _ = key.set_value("IconBackgroundColor", &"FF18181B");
        }
        let wide: Vec<u16> = APP_ID.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call.
        unsafe {
            windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(wide.as_ptr())
        };
        let _ = ICON.set(icon);
    }

    pub fn play(sound: &'static [u8]) {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
        // SAFETY: the WAV data is 'static, so it outlives the asynchronous playback.
        unsafe {
            PlaySoundW(
                sound.as_ptr() as _,
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
        };
    }

    pub fn show(app: &AppHandle, title: &str, body: &str, meta: &str, sticky: bool, button: &str) {
        use tauri_winrt_notification::{IconCrop, Scenario, Toast};
        let mut toast = Toast::new(APP_ID)
            .title(title)
            .text1(body)
            .text2(meta)
            .sound(None) // the app plays its own sound
            .add_button(button, "show");
        if sticky {
            toast = toast.scenario(Scenario::Reminder); // stays until dismissed
        }
        if let Some(icon) = ICON.get() {
            toast = toast.icon(icon, IconCrop::Square, "Claudock");
        }
        let app = app.clone();
        let _ = toast
            .on_activated(move |_| {
                crate::show_main(&app);
                Ok(())
            })
            .show();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn durations() {
        assert_eq!(super::format_duration(42), "42 s");
        assert_eq!(super::format_duration(194), "3 min 14 s");
        assert_eq!(super::format_duration(3720), "1 h 02 min");
    }
}
