//! Log file for support: what the app saw (game windows, hotkeys, errors).
//! A few small files, rotated; users can open the folder from the settings.

use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::{Builder, RotationStrategy, Target, TargetKind, TimezoneStrategy};

const FILE_NAME: &str = "domanage";

/// The log plugin. In portable mode the logs go to `data/logs` next to the
/// executable, like everything else.
pub fn plugin<R: Runtime>(portable: Option<&Path>) -> tauri::plugin::TauriPlugin<R> {
    let file = match portable {
        Some(dir) => TargetKind::Folder {
            path: dir.join("logs"),
            file_name: Some(FILE_NAME.into()),
        },
        None => TargetKind::LogDir {
            file_name: Some(FILE_NAME.into()),
        },
    };
    Builder::new()
        .clear_targets()
        .targets([Target::new(file), Target::new(TargetKind::Stdout)])
        .level(log::LevelFilter::Info)
        // The window and webview crates are chatty at info level.
        .level_for("tao", log::LevelFilter::Warn)
        .level_for("wry", log::LevelFilter::Warn)
        .max_file_size(512 * 1024)
        .rotation_strategy(RotationStrategy::KeepSome(3))
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .build()
}

/// Sends panics to the log too (they would otherwise only reach stderr).
pub fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        default(info);
    }));
}

pub fn dir(app: &AppHandle) -> Option<PathBuf> {
    match crate::portable::data_dir() {
        Some(data) => Some(data.join("logs")),
        None => app.path().app_log_dir().ok(),
    }
}

/// Opens the logs folder in Finder / Explorer.
pub fn open_dir(app: &AppHandle) {
    let Some(dir) = dir(app) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(e) = std::process::Command::new(opener).arg(&dir).spawn() {
        log::warn!("could not open the logs folder {}: {e}", dir.display());
    }
}
