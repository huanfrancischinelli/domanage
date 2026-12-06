use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use crate::error::{AppError, AppResult};

/// Argument passed when the system opens the app at login.
pub const MINIMIZED_ARG: &str = "--minimized";

/// Turns launch-at-login on or off (only touches it if it changed).
pub fn apply(app: &AppHandle, enabled: bool) -> AppResult<()> {
    let al = app.autolaunch();
    if al.is_enabled().unwrap_or(false) == enabled {
        return Ok(());
    }
    let res = if enabled { al.enable() } else { al.disable() };
    res.map_err(|e| AppError::Autostart {
        detail: e.to_string(),
    })
}
