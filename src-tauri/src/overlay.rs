//! Floating bar: a small always-on-top window with one button per account.

use tauri::{AppHandle, Manager, PhysicalPosition};

use crate::platform;
use crate::state::AppState;

pub const LABEL: &str = "overlay";

/// Puts the bar at its saved position or, if none, at the top of the primary screen.
pub fn restore_position(app: &AppHandle) {
    let Some(w) = app.get_webview_window(LABEL) else { return };
    let saved = app.state::<AppState>().0.lock().unwrap().config.overlay_position;
    let pos = match saved {
        Some((x, y)) => PhysicalPosition::new(x, y),
        None => match w.primary_monitor() {
            Ok(Some(m)) => PhysicalPosition::new(
                m.position().x + m.size().width as i32 / 2 - 200,
                m.position().y + 12,
            ),
            _ => PhysicalPosition::new(200, 12),
        },
    };
    let _ = w.set_position(pos);
}

/// Shows or hides the bar. Showing a window on Windows steals focus, so
/// focus is given back to the game if an account had it.
pub fn set_visible(app: &AppHandle, visible: bool) {
    let Some(w) = app.get_webview_window(LABEL) else { return };
    if !visible {
        let _ = w.hide();
        return;
    }
    let prev = platform::foreground();
    let _ = w.show();
    let _ = w.set_always_on_top(true);
    if let Some(f) = prev {
        if f.pid != std::process::id() {
            platform::focus(f.id);
        }
    }
}
