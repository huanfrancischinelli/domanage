//! Automatic updates: checks GitHub Releases for a newer signed version and,
//! when the user asks, downloads it, installs it and restarts the app.
//! Portable copies only get notified (they are updated by hand).

use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::{AppError, AppResult};
use crate::state::{self, AppState};

/// First check a little after startup, then twice a day.
const FIRST_CHECK: Duration = Duration::from_secs(15);
const CHECK_EVERY: Duration = Duration::from_secs(12 * 60 * 60);

pub const RELEASES_URL: &str = "https://github.com/huanfrancischinelli/domanage/releases/latest";

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub notes: Option<String>,
}

/// The update found by the last check, ready to be installed.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

fn err(e: impl std::fmt::Display) -> AppError {
    AppError::Update {
        detail: e.to_string(),
    }
}

pub fn start(app: AppHandle) {
    app.manage(Pending::default());
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            let enabled = app.state::<AppState>().lock().config.check_updates;
            if enabled {
                if let Err(e) = check(&app).await {
                    log::warn!("update check failed: {e:?}");
                }
            }
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

/// Asks GitHub for a newer version. Returns it (and shows it in the app) if any.
pub async fn check(app: &AppHandle) -> AppResult<Option<UpdateInfo>> {
    let update = app.updater().map_err(err)?.check().await.map_err(err)?;
    let info = update.as_ref().map(|u| UpdateInfo {
        version: u.version.clone(),
        notes: u.body.clone(),
    });
    match &info {
        Some(i) => log::info!("update available: {}", i.version),
        None => log::info!("no update available"),
    }
    *app.state::<Pending>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = update;
    let changed = {
        let st = app.state::<AppState>();
        let mut s = st.lock();
        let changed = s.update != info;
        s.update = info.clone();
        changed
    };
    if changed {
        state::emit_snapshot(app);
    }
    Ok(info)
}

/// Downloads and installs the pending update, then restarts the app.
/// On Windows the installer closes the app by itself.
pub async fn install(app: &AppHandle) -> AppResult<()> {
    if app.state::<AppState>().lock().portable {
        return Err(err("portable copies are updated by hand"));
    }
    let pending = app
        .state::<Pending>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    let Some(update) = pending else {
        return Err(err("no update to install"));
    };
    log::info!("installing update {}", update.version);
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            log::error!("update failed: {e}");
            err(e)
        })?;
    app.restart();
}

pub fn open_releases_page() {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener).arg(RELEASES_URL).spawn();
}
