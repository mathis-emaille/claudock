//! Tray icon and its menu.

use crate::i18n::{tr, Key};
use crate::{show_main, widget};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

pub fn build(app: &tauri::App) -> tauri::Result<()> {
    // English until the interface reports its language (see `relabel`).
    let show = MenuItem::with_id(app, "show", tr("en", Key::TrayShow), true, None::<&str>)?;
    let widget = MenuItem::with_id(app, "widget", tr("en", Key::TrayWidget), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", tr("en", Key::TrayQuit), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &widget, &quit])?;
    app.manage(Items { show, widget, quit });
    TrayIconBuilder::new()
        .icon(app.default_window_icon().expect("bundled icon").clone())
        .tooltip("Claudock")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "show" => show_main(app),
            "widget" => {
                // Creating a window from the event loop thread deadlocks on Windows.
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = widget::set_visible(&app, None);
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Tray menu entries, kept to translate them when the interface language changes.
struct Items {
    show: MenuItem<Wry>,
    widget: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn relabel(app: &AppHandle, lang: &str) {
    if let Some(items) = app.try_state::<Items>() {
        let _ = items.show.set_text(tr(lang, Key::TrayShow));
        let _ = items.widget.set_text(tr(lang, Key::TrayWidget));
        let _ = items.quit.set_text(tr(lang, Key::TrayQuit));
    }
}
