use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    time::Instant,
};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::{self, Config, SortMode};
use crate::platform::RawWindow;
use crate::turns::TurnLearner;
use crate::updater::UpdateInfo;

/// An open Dofus client window.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWindow {
    pub id: u64,
    pub pid: u32,
    pub title: String,
    pub character: Option<String>,
    pub class: Option<String>,
}

impl GameWindow {
    pub fn from_raw(raw: RawWindow) -> Self {
        let (character, class) = parse_title(&raw.title);
        Self {
            id: raw.id,
            pid: raw.pid,
            title: raw.title,
            character,
            class,
        }
    }

    /// Stable key: the character name or, before login, the PID.
    pub fn key(&self) -> String {
        match &self.character {
            Some(c) => c.clone(),
            None => format!("pid:{}", self.pid),
        }
    }
}

/// Logged-in Dofus 3 title: "Character - Class - version - Release".
/// Before login it is "Dofus 3.x.y.z - Release", which has no character.
pub fn parse_title(title: &str) -> (Option<String>, Option<String>) {
    let parts: Vec<&str> = title.split(" - ").map(str::trim).collect();
    if parts.len() < 2 || !is_character_name(parts[0]) {
        return (None, None);
    }
    let class = parts
        .get(1)
        .filter(|c| !c.is_empty() && !c.starts_with(|ch: char| ch.is_ascii_digit()))
        .map(|c| c.to_string());
    (Some(parts[0].to_string()), class)
}

/// Dofus character names have no spaces and are never just "Dofus".
pub fn is_character_name(s: &str) -> bool {
    !s.is_empty() && !s.contains(char::is_whitespace) && !s.eq_ignore_ascii_case("dofus")
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: u64,
    pub key: String,
    pub character: Option<String>,
    pub class: Option<String>,
    pub title: String,
    pub slot: usize,
    pub hotkey: Option<String>,
    pub initiative: Option<u32>,
    pub focused: bool,
    /// It is this account's turn in the fight (last window that requested attention).
    pub turn: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub version: &'static str,
    pub os: &'static str,
    pub turn_detection: bool,
    /// macOS: the Accessibility permission was granted (always true elsewhere).
    pub accessibility: bool,
    pub portable: bool,
    pub config_path: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStatus {
    /// Paused by the user: the keys go back to the system.
    pub paused: bool,
    /// Hotkeys the system refused (usually already taken by another program).
    pub errors: Vec<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub accounts: Vec<AccountView>,
    pub config: Config,
    pub capabilities: Capabilities,
    pub hotkeys: HotkeyStatus,
    /// A newer version found by the update check.
    pub update: Option<UpdateInfo>,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Slot(usize),
    Next,
    Prev,
}

pub struct Inner {
    pub config: Config,
    pub config_path: PathBuf,
    pub windows: Vec<GameWindow>,
    pub foreground: Option<u64>,
    pub learner: TurnLearner,
    /// Currently registered hotkeys (hotkey id -> action).
    pub bindings: Vec<(u32, Action)>,
    pub hotkeys_active: bool,
    /// Forces the watcher to register the hotkeys again (config changed).
    pub hotkeys_dirty: bool,
    /// Suspended while the user records a new hotkey in the settings.
    pub hotkeys_suspended: bool,
    pub hotkeys_paused: bool,
    pub hotkey_errors: Vec<String>,
    pub turn_detection: bool,
    pub accessibility: bool,
    pub portable: bool,
    /// UI language actually in use (resolved by the interface), for the tray menu.
    pub locale: String,
    /// Account whose turn it is (last window that requested attention) and when.
    pub turn: Option<(u64, Instant)>,
    /// Save the overlay position once it stops moving.
    pub overlay_save_at: Option<Instant>,
    pub update: Option<UpdateInfo>,
}

pub struct AppState(pub Mutex<Inner>);

impl AppState {
    pub fn new(config: Config, config_path: PathBuf, portable: bool) -> Self {
        Self(Mutex::new(Inner {
            config,
            config_path,
            windows: Vec::new(),
            foreground: None,
            learner: TurnLearner::default(),
            bindings: Vec::new(),
            hotkeys_active: false,
            hotkeys_dirty: true,
            hotkeys_suspended: false,
            hotkeys_paused: false,
            hotkey_errors: Vec::new(),
            turn_detection: false,
            accessibility: true,
            portable,
            locale: "en".into(),
            turn: None,
            overlay_save_at: None,
            update: None,
        }))
    }

    /// Locks the state. A panic elsewhere while holding the lock must not
    /// make every later call panic too, so a poisoned lock is recovered.
    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Inner {
    /// Open windows in the order they get their slots (F1, F2, ...).
    pub fn ordered(&self) -> Vec<GameWindow> {
        let pos = |k: &str| {
            self.config
                .order
                .iter()
                .position(|o| o == k)
                .unwrap_or(usize::MAX)
        };
        let mut v = self.windows.clone();
        match self.config.sort_mode {
            SortMode::Initiative => v.sort_by_key(|w| {
                let k = w.key();
                let ini = self.config.initiative.get(&k).copied().unwrap_or(0);
                (std::cmp::Reverse(ini), pos(&k), w.pid)
            }),
            SortMode::Manual | SortMode::Combat => v.sort_by_key(|w| (pos(&w.key()), w.pid)),
        }
        v
    }

    pub fn accounts(&self) -> Vec<AccountView> {
        self.ordered()
            .into_iter()
            .enumerate()
            .map(|(slot, w)| {
                let key = w.key();
                AccountView {
                    id: w.id,
                    initiative: self.config.initiative.get(&key).copied(),
                    hotkey: self
                        .config
                        .slot_hotkeys
                        .get(slot)
                        .filter(|h| !h.is_empty())
                        .cloned(),
                    focused: self.foreground == Some(w.id),
                    turn: self.turn.is_some_and(|(id, _)| id == w.id),
                    key,
                    character: w.character,
                    class: w.class,
                    title: w.title,
                    slot,
                }
            })
            .collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            accounts: self.accounts(),
            config: self.config.clone(),
            capabilities: Capabilities {
                version: env!("CARGO_PKG_VERSION"),
                os: std::env::consts::OS,
                turn_detection: self.turn_detection,
                accessibility: self.accessibility,
                portable: self.portable,
                config_path: self.config_path.display().to_string(),
            },
            hotkeys: HotkeyStatus {
                paused: self.hotkeys_paused,
                errors: self.hotkey_errors.clone(),
            },
            update: self.update.clone(),
        }
    }

    /// Appends characters seen for the first time to the end of the order.
    pub fn register_new_characters(&mut self) -> bool {
        let mut changed = false;
        for w in &self.windows {
            if let Some(c) = &w.character {
                if !self.config.order.contains(c) {
                    self.config.order.push(c.clone());
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn save(&self) {
        config::save(&self.config_path, &self.config);
    }
}

/// Sends the current state to the UI and refreshes the tray menu.
pub fn emit_snapshot(app: &AppHandle) {
    let (snap, locale) = {
        let st = app.state::<AppState>();
        let s = st.lock();
        (s.snapshot(), s.locale.clone())
    };
    let _ = app.emit("snapshot", &snap);
    crate::tray::update(
        app,
        &snap.accounts,
        snap.hotkeys.paused,
        snap.config.show_overlay,
        &locale,
    );
}

#[cfg(test)]
mod tests {
    use super::parse_title;

    #[test]
    fn parses_dofus3_titles() {
        assert_eq!(
            parse_title("Someone-Iop - Iop - 3.1.15.12 - Release"),
            (Some("Someone-Iop".into()), Some("Iop".into()))
        );
        assert_eq!(parse_title("Dofus"), (None, None));
        assert_eq!(parse_title("Dofus - 3.1.15.12"), (None, None));
        assert_eq!(
            parse_title("Name - 3.1.15.12 - Release"),
            (Some("Name".into()), None)
        );
        assert_eq!(parse_title("Dofus 3.7.14.18 - Release"), (None, None));
    }
}
