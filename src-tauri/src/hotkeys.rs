use std::str::FromStr;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::platform;
use crate::state::{Action, AppState};

pub fn parse(s: &str) -> AppResult<Shortcut> {
    Shortcut::from_str(s).map_err(|_| AppError::InvalidHotkey {
        hotkey: s.to_string(),
    })
}

/// Validates the hotkeys in the config (format and duplicates).
pub fn validate(config: &Config) -> AppResult<()> {
    let mut seen: Vec<(u32, &str)> = Vec::new();
    let all = config
        .slot_hotkeys
        .iter()
        .chain([&config.next_hotkey, &config.prev_hotkey])
        .filter(|s| !s.is_empty());
    for s in all {
        let id = parse(s)?.id();
        if let Some((_, other)) = seen.iter().find(|(i, _)| *i == id) {
            return Err(AppError::DuplicateHotkey {
                first: other.to_string(),
                second: s.to_string(),
            });
        }
        seen.push((id, s));
    }
    Ok(())
}

fn bindings_for(config: &Config) -> Vec<(String, Shortcut, Action)> {
    let slots = config
        .slot_hotkeys
        .iter()
        .enumerate()
        .map(|(i, s)| (s, Action::Slot(i)));
    let nav = [
        (&config.next_hotkey, Action::Next),
        (&config.prev_hotkey, Action::Prev),
    ];
    slots
        .chain(nav)
        .filter_map(|(s, action)| parse(s).ok().map(|sc| (s.clone(), sc, action)))
        .collect()
}

/// Registers (or releases) the global hotkeys. Must not be called on the main
/// thread nor with the state locked: the plugin dispatches to the main thread.
pub fn apply(app: &AppHandle, active: bool) {
    let wanted = {
        let st = app.state::<AppState>();
        let s = st.lock();
        if active {
            bindings_for(&s.config)
        } else {
            Vec::new()
        }
    };
    let gs = app.global_shortcut();
    if let Err(e) = gs.unregister_all() {
        eprintln!("failed to release hotkeys: {e}");
    }
    let mut registered = Vec::new();
    let mut errors = Vec::new();
    for (name, sc, action) in wanted {
        match gs.register(sc) {
            Ok(()) => registered.push((sc.id(), action)),
            Err(e) => {
                eprintln!("failed to register hotkey {name}: {e}");
                errors.push(name);
            }
        }
    }
    let errors_changed = {
        let st = app.state::<AppState>();
        let mut s = st.lock();
        s.bindings = registered;
        s.hotkeys_active = active;
        s.hotkeys_dirty = false;
        // With no active hotkeys there is nothing to report; keep the last result.
        if active && s.hotkey_errors != errors {
            s.hotkey_errors = errors;
            true
        } else {
            false
        }
    };
    if errors_changed {
        crate::state::emit_snapshot(app);
    }
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let target = {
        let st = app.state::<AppState>();
        let s = st.lock();
        let Some(action) = s
            .bindings
            .iter()
            .find(|(id, _)| *id == shortcut.id())
            .map(|(_, a)| *a)
        else {
            return;
        };
        let ordered = s.ordered();
        let n = ordered.len();
        if n == 0 {
            return;
        }
        let current = ordered.iter().position(|w| Some(w.id) == s.foreground);
        let idx = match (action, current) {
            (Action::Slot(i), _) => i,
            (Action::Next, Some(c)) => (c + 1) % n,
            (Action::Prev, Some(c)) => (c + n - 1) % n,
            (_, None) => 0,
        };
        match ordered.get(idx) {
            Some(w) => w.id,
            None => return,
        }
    };
    focus(app, target);
}

pub fn set_paused(app: &AppHandle, paused: bool) {
    {
        let st = app.state::<AppState>();
        let mut s = st.lock();
        s.hotkeys_paused = paused;
        s.hotkeys_dirty = true;
    }
    crate::state::emit_snapshot(app);
}

/// Focuses a window and updates the known focus right away (without waiting for the next tick).
pub fn focus(app: &AppHandle, id: u64) -> bool {
    let ok = platform::focus(id);
    if ok {
        app.state::<AppState>().lock().foreground = Some(id);
    }
    ok
}

/// "KeyA" -> "A", "Digit1" -> "1", "Control+F1" -> "Ctrl+F1" (for the tray menu).
pub fn pretty(h: &str) -> String {
    h.split('+')
        .map(|p| {
            let p = p.strip_prefix("Key").filter(|r| r.len() == 1).unwrap_or(p);
            let p = p.strip_prefix("Digit").unwrap_or(p);
            match p {
                "Control" => "Ctrl",
                "Super" => "Cmd",
                other => other,
            }
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_codes_recorded_by_the_ui() {
        for s in [
            "F1",
            "F8",
            "KeyA",
            "Digit1",
            "Numpad3",
            "Tab",
            "Backquote",
            "Control+F1",
            "Alt+Shift+KeyQ",
            "Super+Digit2",
        ] {
            assert!(parse(s).is_ok(), "{s}");
        }
    }

    #[test]
    fn rejects_duplicates() {
        let c = Config {
            next_hotkey: "F3".into(),
            ..Default::default()
        };
        assert!(matches!(
            validate(&c),
            Err(AppError::DuplicateHotkey { .. })
        ));
    }

    #[test]
    fn prettifies_hotkeys() {
        assert_eq!(pretty("Control+KeyA"), "Ctrl+A");
        assert_eq!(pretty("Digit1"), "1");
        assert_eq!(pretty("F5"), "F5");
    }
}
