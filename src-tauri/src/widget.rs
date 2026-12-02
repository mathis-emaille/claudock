//! The always-on-top widget window (bar or card).

use crate::show_main;
use tauri::{AppHandle, Emitter, Manager};

const LABEL: &str = "widget";

/// Shows, hides or toggles (`show: None`) the widget. Async because creating a
/// window from a synchronous command deadlocks on Windows.
#[tauri::command]
pub async fn toggle_widget(app: AppHandle, show: Option<bool>) -> Result<bool, String> {
    set_visible(&app, show)
}

/// Opening the widget hides the panel; closing it brings the panel back.
pub fn set_visible(app: &AppHandle, show: Option<bool>) -> Result<bool, String> {
    let existing = app.get_webview_window(LABEL);
    let visible = existing
        .as_ref()
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    let want = show.unwrap_or(!visible);
    match (existing, want) {
        (Some(w), false) => {
            let _ = w.close();
            show_main(app);
        }
        (Some(w), true) if !visible => {
            let _ = w.show();
            hide_main(app);
        }
        (None, true) => {
            tauri::WebviewWindowBuilder::new(
                app,
                LABEL,
                tauri::WebviewUrl::App("widget.html".into()),
            )
            .title("Claudock widget")
            .inner_size(270.0, 64.0)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .visible(false) // the page shows itself once positioned
            .build()
            .map_err(|e| e.to_string())?;
            hide_main(app);
        }
        _ => {}
    }
    let _ = app.emit("widget", want);
    Ok(want)
}

fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

/// Moves and resizes the widget in one call (physical pixels), so the expand
/// animation does not stutter between two separate window updates.
#[tauri::command]
pub fn widget_bounds(app: AppHandle, x: i32, y: i32, w: i32, h: i32) -> Result<(), String> {
    let win = app.get_webview_window(LABEL).ok_or("widget is not open")?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOOWNERZORDER,
        };
        let hwnd = win.hwnd().map_err(|e| e.to_string())?;
        // SAFETY: hwnd is a live window handle owned by this process.
        unsafe {
            SetWindowPos(
                hwnd.0 as _,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = win.set_size(tauri::PhysicalSize::new(w.max(1) as u32, h.max(1) as u32));
        win.set_position(tauri::PhysicalPosition::new(x, y))
            .map_err(|e| e.to_string())
    }
}

/// Sets the visible and clickable part of the widget (physical pixels, relative
/// to the window). The window keeps the size of the fully open widget, so
/// opening and closing the detail never resizes it (a resize makes WebView2
/// show a stale frame, seen as a flicker); outside this region the window is
/// neither drawn nor hit-tested, so clicks reach what lies below.
#[tauri::command]
pub fn widget_region(app: AppHandle, x: i32, y: i32, w: i32, h: i32) -> Result<(), String> {
    let win = app.get_webview_window(LABEL).ok_or("widget is not open")?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
        let hwnd = win.hwnd().map_err(|e| e.to_string())?;
        // SAFETY: hwnd is a live window handle owned by this process; the system
        // takes ownership of the region once SetWindowRgn succeeds.
        unsafe {
            let rgn = CreateRectRgn(x, y, x + w.max(1), y + h.max(1));
            SetWindowRgn(hwnd.0 as _, rgn, 1);
        }
    }
    #[cfg(not(windows))]
    let _ = (win, x, y, w, h);
    Ok(())
}

/// The Windows taskbar is topmost too: re-assert our z-order so the widget stays above it.
pub fn keep_on_top(app: &AppHandle) {
    #[cfg(windows)]
    if let Some(hwnd) = app.get_webview_window(LABEL).and_then(|w| w.hwnd().ok()) {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        // SAFETY: hwnd is a live window handle owned by this process.
        unsafe {
            SetWindowPos(
                hwnd.0 as _,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
    }
    #[cfg(not(windows))]
    let _ = app;
}
