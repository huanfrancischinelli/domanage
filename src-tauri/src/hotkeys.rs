use std::str::FromStr;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::platform::{self, FnMods};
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
        log::warn!("failed to release hotkeys: {e}");
    }
    let mut registered = Vec::new();
    let mut errors = Vec::new();
    for (name, sc, action) in wanted {
        match gs.register(sc) {
            Ok(()) => registered.push((sc.id(), action)),
            Err(e) => {
                log::warn!("failed to register hotkey {name}: {e}");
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
    if !ok {
        log::warn!("the system refused to focus window {id}");
    }
    if ok {
        app.state::<AppState>().lock().foreground = Some(id);
    }
    ok
}

/// macOS: lets the F-row act as F1–F12 without `fn` while the hotkeys are
/// active. Safe to call repeatedly; it only starts once (needs Accessibility).
pub fn start_fn_keys(app: &AppHandle) {
    let handle = app.clone();
    platform::start_fn_key_tap(Box::new(move |fkey, mods, pressed| {
        on_fn_key(&handle, fkey, mods, pressed)
    }));
}

fn fn_shortcut(fkey: u8, m: FnMods) -> Option<Shortcut> {
    let code = match fkey {
        1 => Code::F1,
        2 => Code::F2,
        3 => Code::F3,
        4 => Code::F4,
        5 => Code::F5,
        6 => Code::F6,
        7 => Code::F7,
        8 => Code::F8,
        9 => Code::F9,
        10 => Code::F10,
        11 => Code::F11,
        12 => Code::F12,
        _ => return None,
    };
    let mut mods = Modifiers::empty();
    mods.set(Modifiers::SHIFT, m.shift);
    mods.set(Modifiers::CONTROL, m.control);
    mods.set(Modifiers::ALT, m.alt);
    mods.set(Modifiers::SUPER, m.command);
    Some(Shortcut::new(Some(mods), code))
}

/// Whether the action would switch to an open account.
fn action_has_account(action: Action, accounts: usize) -> bool {
    match action {
        Action::Slot(i) => i < accounts,
        Action::Next | Action::Prev => accounts > 0,
    }
}

/// Runs on the event tap's thread: answers fast, the action runs on the main thread.
fn on_fn_key(app: &AppHandle, fkey: u8, mods: FnMods, pressed: bool) -> bool {
    let Some(sc) = fn_shortcut(fkey, mods) else {
        return false;
    };
    // Only keys that would switch to an open account are taken; the others
    // keep their system function (brightness, Mission Control, media...).
    let bound = {
        let st = app.state::<AppState>();
        let s = st.lock();
        s.hotkeys_active
            && s.bindings
                .iter()
                .find(|(id, _)| *id == sc.id())
                .is_some_and(|(_, action)| action_has_account(*action, s.windows.len()))
    };
    if bound && pressed {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || on_shortcut(&handle, &sc));
    }
    bound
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
    fn fn_row_keys_match_configured_hotkeys() {
        let none = FnMods::default();
        assert_eq!(
            fn_shortcut(1, none).unwrap().id(),
            parse("F1").unwrap().id()
        );
        assert_eq!(
            fn_shortcut(8, none).unwrap().id(),
            parse("F8").unwrap().id()
        );
        let ctrl = FnMods {
            control: true,
            ..Default::default()
        };
        assert_eq!(
            fn_shortcut(2, ctrl).unwrap().id(),
            parse("Control+F2").unwrap().id()
        );
        assert_ne!(
            fn_shortcut(2, ctrl).unwrap().id(),
            parse("F2").unwrap().id()
        );
    }

    #[test]
    fn fn_row_only_takes_slots_with_an_account() {
        assert!(action_has_account(Action::Slot(0), 2));
        assert!(action_has_account(Action::Slot(1), 2));
        assert!(!action_has_account(Action::Slot(2), 2));
        assert!(!action_has_account(Action::Next, 0));
        assert!(action_has_account(Action::Prev, 1));
    }

    #[test]
    fn prettifies_hotkeys() {
        assert_eq!(pretty("Control+KeyA"), "Ctrl+A");
        assert_eq!(pretty("Digit1"), "1");
        assert_eq!(pretty("F5"), "F5");
    }
}
