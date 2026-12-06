use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::config::{HotkeyScope, SortMode};
use crate::hotkeys;
use crate::state::{self, AppState, Snapshot};

#[tauri::command]
pub fn get_snapshot(state: State<AppState>) -> Snapshot {
    state.0.lock().unwrap().snapshot()
}

#[tauri::command]
pub fn focus_account(app: AppHandle, id: u64) -> bool {
    hotkeys::focus(&app, id)
}

/// `keys`: a nova ordem das contas visíveis. As demais mantêm a ordem relativa, no fim.
#[tauri::command]
pub fn set_order(app: AppHandle, state: State<AppState>, keys: Vec<String>) {
    {
        let mut s = state.0.lock().unwrap();
        let rest: Vec<String> = s.config.order.iter().filter(|k| !keys.contains(k)).cloned().collect();
        s.config.order = keys.into_iter().filter(|k| !k.starts_with("pid:")).chain(rest).collect();
        s.save();
    }
    state::emit_snapshot(&app);
}

#[tauri::command]
pub fn set_initiative(app: AppHandle, state: State<AppState>, key: String, value: Option<u32>) {
    {
        let mut s = state.0.lock().unwrap();
        match value {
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
        let mut s = state.0.lock().unwrap();
        // Ao sair do modo iniciativa, a ordem exibida vira a nova ordem manual.
        if s.config.sort_mode == SortMode::Initiative && mode != SortMode::Initiative {
            let shown: Vec<String> = s.accounts().into_iter().map(|a| a.key).collect();
            let rest: Vec<String> = s.config.order.iter().filter(|k| !shown.contains(k)).cloned().collect();
            s.config.order = shown.into_iter().filter(|k| !k.starts_with("pid:")).chain(rest).collect();
        }
        s.config.sort_mode = mode;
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
}

#[tauri::command]
pub fn update_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Result<(), String> {
    {
        let mut s = state.0.lock().unwrap();
        let mut cfg = s.config.clone();
        cfg.slot_hotkeys = settings.slot_hotkeys.into_iter().map(|h| h.trim().to_string()).collect();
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
            return Err("Informe ao menos um nome de processo.".into());
        }
        hotkeys::validate(&cfg)?;
        cfg.show_overlay = settings.show_overlay;
        cfg.overlay_vertical = settings.overlay_vertical;
        cfg.overlay_opacity = settings.overlay_opacity.clamp(0.3, 1.0);
        cfg.launch_at_login = settings.launch_at_login;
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
        let mut s = state.0.lock().unwrap();
        s.config.show_overlay = visible;
        s.save();
    }
    state::emit_snapshot(&app);
}

#[tauri::command]
pub fn reset_overlay_position(app: AppHandle, state: State<AppState>) {
    {
        let mut s = state.0.lock().unwrap();
        s.config.overlay_position = None;
        s.save();
    }
    crate::overlay::restore_position(&app);
}

/// Pausa/retoma os atalhos (as teclas voltam a funcionar nos outros programas).
#[tauri::command]
pub fn set_hotkeys_paused(app: AppHandle, paused: bool) {
    crate::hotkeys::set_paused(&app, paused);
}

/// Suspende os atalhos enquanto a interface grava uma tecla nova.
#[tauri::command]
pub fn suspend_hotkeys(state: State<AppState>, suspend: bool) {
    let mut s = state.0.lock().unwrap();
    s.hotkeys_suspended = suspend;
    s.hotkeys_dirty = true;
}
