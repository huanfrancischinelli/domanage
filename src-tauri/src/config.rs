use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortMode {
    /// Order set by dragging in the list.
    #[default]
    Manual,
    /// Highest initiative (entered by the user) first.
    Initiative,
    /// Order learned from the turn sequence in fights.
    Combat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyScope {
    /// Hotkeys are only registered while a Dofus window has focus.
    DofusFocused,
    /// Hotkeys are reserved for the app at all times (exclusive).
    #[default]
    Always,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// "auto" (system language) or a language code: fr, en, es, pt, de, it.
    pub language: String,
    /// Character order (key = character name).
    pub order: Vec<String>,
    pub initiative: HashMap<String, u32>,
    pub sort_mode: SortMode,
    /// Hotkey for each slot (index 0 = 1st account). Empty string = none.
    pub slot_hotkeys: Vec<String>,
    pub next_hotkey: String,
    pub prev_hotkey: String,
    pub hotkey_scope: HotkeyScope,
    pub auto_focus_turn: bool,
    /// Game process names (no extension, case-insensitive).
    pub process_names: Vec<String>,
    pub show_overlay: bool,
    pub overlay_vertical: bool,
    /// 0.3 to 1.0
    pub overlay_opacity: f64,
    /// Physical position (pixels) of the overlay; None = top of the primary screen.
    pub overlay_position: Option<(i32, i32)>,
    pub launch_at_login: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            order: Vec::new(),
            initiative: HashMap::new(),
            sort_mode: SortMode::Manual,
            slot_hotkeys: (1..=8).map(|i| format!("F{i}")).collect(),
            next_hotkey: String::new(),
            prev_hotkey: String::new(),
            hotkey_scope: HotkeyScope::Always,
            auto_focus_turn: false,
            process_names: vec!["Dofus".into()],
            show_overlay: true,
            overlay_vertical: false,
            overlay_opacity: 0.92,
            overlay_position: None,
            launch_at_login: false,
        }
    }
}

/// Loads the config; if there is none yet, copies it from `legacy` (the folder
/// used before the app was renamed).
pub fn load(path: &Path, legacy: Option<&Path>) -> Config {
    if !path.exists() {
        if let Some(old) = legacy.filter(|p| p.is_file()) {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::copy(old, path);
        }
    }
    let mut config: Config = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    // Older versions could save pre-login titles ("Dofus 3.x") as characters.
    config.order.retain(|k| crate::state::is_character_name(k));
    config.initiative.retain(|k, _| crate::state::is_character_name(k));
    config
}

pub fn save(path: &Path, config: &Config) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    match serde_json::to_string_pretty(config) {
        Ok(json) => {
            if let Err(e) = fs::write(path, json) {
                eprintln!("failed to save config: {e}");
            }
        }
        Err(e) => eprintln!("failed to serialize config: {e}"),
    }
}
