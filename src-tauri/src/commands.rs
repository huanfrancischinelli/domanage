use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::config::{HotkeyScope, SortMode};
use crate::error::{AppError, AppResult};
use crate::state::{self, AppState, Snapshot};
use crate::{hotkeys, platform};

pub const LANGUAGES: [&str; 6] = ["fr", "en", "es", "pt", "de", "it"];

#[tauri::command]
pub fn get_snapshot(state: State<AppState>) -> Snapshot {
    state.lock().snapshot()
}

#[tauri::command]
pub fn focus_account(app: AppHandle, id: u64) -> bool {
    hotkeys::focus(&app, id)
}

/// `keys`: the new order of the visible accounts. The others keep their relative order, at the end.
#[tauri::command]
pub fn set_order(app: AppHandle, state: State<AppState>, keys: Vec<String>) {
    {
        let mut s = state.lock();
        let rest: Vec<String> = s
            .config
            .order
            .iter()
            .filter(|k| !keys.contains(k))
            .cloned()
            .collect();
        s.config.order = keys
            .into_iter()
            .filter(|k| !k.starts_with("pid:"))
            .chain(rest)
            .collect();
        s.save();
    }
    state::emit_snapshot(&app);
}

#[tauri::command]
pub fn set_initiative(app: AppHandle, state: State<AppState>, key: String, value: Option<u32>) {
    {
        let mut s = state.lock();
        if !state::is_character_name(&key) {
            return;
        }
        match value.filter(|v| *v <= 100_000) {
            Some(v) => s.config.initiative.insert(key, v),
            None => s.config.initiative.remove(&key),
        };
        s.save();
    }
    state::emit_snapshot(&app);
}

#[tauri::command]
pub fn set_sort_mode(app: AppHandle, state: State<AppState>, mode: SortMode) {
    {
        let mut s = state.lock();
        // When leaving initiative mode, the order on screen becomes the new manual order.
        if s.config.sort_mode == SortMode::Initiative && mode != SortMode::Initiative {
            let shown: Vec<String> = s.accounts().into_iter().map(|a| a.key).collect();
            let rest: Vec<String> = s
                .config
                .order
                .iter()
                .filter(|k| !shown.contains(k))
                .cloned()
                .collect();
            s.config.order = shown
                .into_iter()
                .filter(|k| !k.starts_with("pid:"))
                .chain(rest)
                .collect();
        }
        s.config.sort_mode = mode;
        s.save();
    }
    state::emit_snapshot(&app);
}

/// `language`: the user's choice ("auto" or a code); `resolved`: the language
/// actually shown (the UI resolves "auto" from the system language).
#[tauri::command]
pub fn set_language(app: AppHandle, state: State<AppState>, language: String, resolved: String) {
    {
        let mut s = state.lock();
        if language == "auto" || LANGUAGES.contains(&language.as_str()) {
            s.config.language = language;
        }
        if LANGUAGES.contains(&resolved.as_str()) {
            s.locale = resolved;
        }
        s.save();
    }
    state::emit_snapshot(&app);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    slot_hotkeys: Vec<String>,
    next_hotkey: String,
    prev_hotkey: String,
    hotkey_scope: HotkeyScope,
    auto_focus_turn: bool,
    process_names: Vec<String>,
    show_overlay: bool,
    overlay_vertical: bool,
    overlay_opacity: f64,
    launch_at_login: bool,
    check_updates: bool,
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: Settings,
) -> AppResult<()> {
    {
        let mut s = state.lock();
        let mut cfg = s.config.clone();
        cfg.slot_hotkeys = settings
            .slot_hotkeys
            .into_iter()
            .map(|h| h.trim().to_string())
            .collect();
        cfg.next_hotkey = settings.next_hotkey.trim().to_string();
        cfg.prev_hotkey = settings.prev_hotkey.trim().to_string();
        cfg.hotkey_scope = settings.hotkey_scope;
        cfg.auto_focus_turn = settings.auto_focus_turn;
        cfg.process_names = settings
            .process_names
            .into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        if cfg.process_names.is_empty() {
            return Err(AppError::NoProcessNames);
        }
        hotkeys::validate(&cfg)?;
        cfg.show_overlay = settings.show_overlay;
        cfg.overlay_vertical = settings.overlay_vertical;
        cfg.overlay_opacity = settings.overlay_opacity.clamp(0.3, 1.0);
        cfg.launch_at_login = settings.launch_at_login;
        cfg.check_updates = settings.check_updates;
        crate::autostart::apply(&app, cfg.launch_at_login)?;
        s.config = cfg;
        s.hotkeys_dirty = true;
        s.save();
    }
    state::emit_snapshot(&app);
    Ok(())
}

#[tauri::command]
pub fn set_overlay_visible(app: AppHandle, state: State<AppState>, visible: bool) {
    {
        let mut s = state.lock();
        s.config.show_overlay = visible;
        s.save();
    }
    state::emit_snapshot(&app);
}

#[tauri::command]
pub fn reset_overlay_position(app: AppHandle, state: State<AppState>) {
    {
        let mut s = state.lock();
        s.config.overlay_position = None;
        s.save();
    }
    crate::overlay::restore_position(&app);
}

/// Pauses/resumes the hotkeys (the keys work again in other programs).
#[tauri::command]
pub fn set_hotkeys_paused(app: AppHandle, paused: bool) {
    hotkeys::set_paused(&app, paused);
}

/// Suspends the hotkeys while the UI records a new key.
#[tauri::command]
pub fn suspend_hotkeys(state: State<AppState>, suspend: bool) {
    let mut s = state.lock();
    s.hotkeys_suspended = suspend;
    s.hotkeys_dirty = true;
}

/// macOS: opens System Settings at Privacy & Security → Accessibility.
#[tauri::command]
pub fn open_accessibility_settings() {
    platform::open_accessibility_settings();
}

#[tauri::command]
pub fn open_logs_folder(app: AppHandle) {
    crate::logging::open_dir(&app);
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> AppResult<Option<crate::updater::UpdateInfo>> {
    crate::updater::check(&app).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> AppResult<()> {
    crate::updater::install(&app).await
}

#[tauri::command]
pub fn open_releases_page() {
    crate::updater::open_releases_page();
}
