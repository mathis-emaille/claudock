//! "Session finished" and "Claude needs you" notifications.
//!
//! On Windows: native toasts under our own AppUserModelID (so they show the
//! Claudock name and icon instead of PowerShell's), silent, with an embedded
//! sound played by the app. Each toast is tagged with its session, so a newer
//! one replaces it and it can be withdrawn once the user has dealt with it.
//! Elsewhere: the Tauri notification plugin.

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
    send(app, &s.session_id, &title, &body, &meta, false, lang);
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
        &s.session_id,
        &title,
        &body,
        &meta_line(s, cfg),
        cfg.sticky_questions,
        lang,
    );
}

fn send(app: &AppHandle, tag: &str, title: &str, body: &str, meta: &str, sticky: bool, lang: &str) {
    #[cfg(windows)]
    {
        let toast = win::Toast {
            tag,
            title,
            body,
            meta,
            sticky,
            button: tr(lang, Key::ShowPanel),
        };
        let app = app.clone();
        if let Err(e) = toast.show(move || crate::show_main(&app)) {
            eprintln!("notification failed: {e}");
        }
    }
    #[cfg(not(windows))]
    {
        use tauri_plugin_notification::NotificationExt;
        let _ = (tag, sticky, lang);
        let _ = app
            .notification()
            .builder()
            .title(title)
            .body(format!("{body}\n{meta}"))
            .show();
    }
}

/// Withdraws the notification of a session (the user dealt with it).
pub fn clear(session_id: &str) {
    #[cfg(windows)]
    win::clear(session_id);
    let _ = session_id;
}

/// Title of the window in the foreground, if any.
pub fn foreground_title() -> Option<String> {
    #[cfg(windows)]
    {
        win::foreground_title()
    }
    #[cfg(not(windows))]
    None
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

    pub struct Toast<'a> {
        pub tag: &'a str,
        pub title: &'a str,
        pub body: &'a str,
        pub meta: &'a str,
        pub sticky: bool,
        pub button: &'a str,
    }

    /// All our toasts share one group; the tag is the session id.
    const GROUP: &str = "sessions";

    impl Toast<'_> {
        /// `on_click` runs when the toast or its button is clicked.
        pub fn show(&self, on_click: impl Fn() + Send + 'static) -> windows::core::Result<()> {
            use windows::core::{IInspectable, HSTRING};
            use windows::Data::Xml::Dom::XmlDocument;
            use windows::Foundation::TypedEventHandler;
            use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(self.xml()))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            toast.SetTag(&HSTRING::from(tag(self.tag)))?;
            toast.SetGroup(&HSTRING::from(GROUP))?;
            toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(
                move |_, _| {
                    on_click();
                    Ok(())
                },
            ))?;
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?
                .Show(&toast)
        }

        fn xml(&self) -> String {
            let icon = ICON
                .get()
                .map(|p| {
                    format!(
                        r#"<image placement="appLogoOverride" src="file:///{}" alt="Claudock"/>"#,
                        esc(&p.display().to_string())
                    )
                })
                .unwrap_or_default();
            // "reminder" keeps the toast on screen until it is dismissed.
            let scenario = if self.sticky {
                r#" scenario="reminder""#
            } else {
                ""
            };
            format!(
                r#"<toast activationType="foreground" launch="show"{scenario}><visual><binding template="ToastGeneric">{icon}<text>{}</text><text>{}</text><text placement="attribution">{}</text></binding></visual><audio silent="true"/><actions><action content="{}" arguments="show" activationType="foreground"/></actions></toast>"#,
                esc(self.title),
                esc(self.body),
                esc(self.meta),
                esc(self.button),
            )
        }
    }

    /// Toast tags are limited to 64 characters; session ids are 36.
    fn tag(id: &str) -> String {
        id.chars().take(64).collect()
    }

    fn esc(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    pub fn clear(session_id: &str) {
        use windows::core::HSTRING;
        use windows::UI::Notifications::ToastNotificationManager;
        if let Ok(history) = ToastNotificationManager::History() {
            let _ = history.RemoveGroupedTagWithId(
                &HSTRING::from(tag(session_id)),
                &HSTRING::from(GROUP),
                &HSTRING::from(APP_ID),
            );
        }
    }

    pub fn foreground_title() -> Option<String> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};
        let mut buf = [0u16; 512];
        // SAFETY: GetForegroundWindow has no preconditions; the buffer outlives the call
        // and its length is passed along.
        let len = unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return None;
            }
            GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32)
        };
        (len > 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

#[cfg(test)]
mod tests {
    /// Shows a real toast, checks it reached the notification center, then
    /// withdraws it. Run by hand: `cargo test -- --ignored toast`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn toast_shows_and_clears() {
        use windows::core::HSTRING;
        use windows::UI::Notifications::ToastNotificationManager;
        let id = "00000000-test-toast";
        let toast = super::win::Toast {
            tag: id,
            title: "Claudock <test> & co",
            body: "Body",
            meta: "pro  ·  claudock",
            sticky: false,
            button: "Show",
        };
        toast.show(|| ()).expect("toast shown");
        let count = || {
            ToastNotificationManager::History()
                .and_then(|h| h.GetHistoryWithId(&HSTRING::from(super::APP_ID)))
                .map(|l| {
                    l.into_iter()
                        .filter(|t| t.Tag().map(|x| x == id).unwrap_or(false))
                        .count()
                })
                .unwrap_or(0)
        };
        std::thread::sleep(std::time::Duration::from_secs(2));
        assert_eq!(count(), 1);
        super::clear(id);
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert_eq!(count(), 0);
    }

    #[test]
    fn durations() {
        assert_eq!(super::format_duration(42), "42 s");
        assert_eq!(super::format_duration(194), "3 min 14 s");
        assert_eq!(super::format_duration(3720), "1 h 02 min");
    }
}
