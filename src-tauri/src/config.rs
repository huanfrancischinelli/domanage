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

/// Version of the settings file format. When a change needs old files to be
/// converted, bump it and add a step to `migrate`.
pub const CONFIG_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// Format version (see CONFIG_VERSION). Files from before it existed read as 0.
    #[serde(default)]
    pub version: u32,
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
    /// Look for new versions on startup and twice a day.
    pub check_updates: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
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
            check_updates: true,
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
    let mut config: Config = match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            // Keep the unreadable file aside instead of overwriting it later.
            log::error!("config is unreadable ({e}); starting with defaults");
            let _ = fs::copy(path, path.with_extension("json.bad"));
            Config::default()
        }),
        Err(_) => Config::default(),
    };
    if config.version > CONFIG_VERSION {
        // Saved by a newer Domanage (the user went back a version): keep a
        // copy, because saving here drops whatever this version doesn't know.
        log::warn!(
            "settings were saved by a newer version (format {}); keeping a copy",
            config.version
        );
        let _ = fs::copy(
            path,
            path.with_extension(format!("json.v{}", config.version)),
        );
    }
    migrate(&mut config);
    // Older versions could save pre-login titles ("Dofus 3.x") as characters.
    config.order.retain(|k| crate::state::is_character_name(k));
    config
        .initiative
        .retain(|k, _| crate::state::is_character_name(k));
    config.overlay_opacity = if config.overlay_opacity.is_finite() {
        config.overlay_opacity.clamp(0.3, 1.0)
    } else {
        0.92
    };
    config
}

/// Brings settings from older formats up to CONFIG_VERSION, one step at a time.
fn migrate(config: &mut Config) {
    if config.version < 1 {
        // 0 -> 1: files from before 1.0 have no version; nothing else changed.
        log::info!("settings migrated to format 1");
    }
    config.version = CONFIG_VERSION;
}

pub fn save(path: &Path, config: &Config) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let json = match serde_json::to_string_pretty(config) {
        Ok(json) => json,
        Err(e) => return log::error!("failed to serialize config: {e}"),
    };
    // Write to a temporary file and rename it over the old one, so a crash or
    // power loss mid-write never leaves a half-written config.
    let tmp = path.with_extension("json.tmp");
    let res = fs::write(&tmp, json).and_then(|()| fs::rename(&tmp, path));
    if let Err(e) = res {
        log::error!("failed to save config: {e}");
        let _ = fs::remove_file(&tmp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_atomically() {
        let dir = std::env::temp_dir().join(format!("domanage-test-{}", std::process::id()));
        let path = dir.join("config.json");
        let c = Config {
            order: vec!["Someone".into(), "Dofus 3.1 - Release".into()],
            ..Default::default()
        };
        save(&path, &c);
        assert!(!path.with_extension("json.tmp").exists());
        let loaded = load(&path, None);
        assert_eq!(loaded.order, vec!["Someone".to_string()]);

        fs::write(&path, "{ not json").unwrap();
        let fallback = load(&path, None);
        assert_eq!(fallback.order, Vec::<String>::new());
        assert!(path.with_extension("json.bad").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn versions_the_settings_format() {
        let dir = std::env::temp_dir().join(format!("domanage-ver-{}", std::process::id()));
        let path = dir.join("config.json");
        fs::create_dir_all(&dir).unwrap();

        // A file from before versioning reads as format 0 and is migrated.
        fs::write(&path, r#"{ "order": ["Someone"] }"#).unwrap();
        let old = load(&path, None);
        assert_eq!(old.version, CONFIG_VERSION);
        assert_eq!(old.order, vec!["Someone".to_string()]);

        // A file from a newer version is loaded and a copy is kept.
        fs::write(&path, r#"{ "version": 99, "order": ["Someone"] }"#).unwrap();
        let newer = load(&path, None);
        assert_eq!(newer.version, CONFIG_VERSION);
        assert!(path.with_extension("json.v99").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
