use std::str::FromStr;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::config::Config;
use crate::platform;
use crate::state::{Action, AppState};

pub fn parse(s: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(s).map_err(|e| format!("Atalho inválido \"{s}\": {e}"))
}

/// Valida os atalhos da configuração (formato e duplicados).
pub fn validate(config: &Config) -> Result<(), String> {
    let mut seen: Vec<(u32, &str)> = Vec::new();
    let all = config
        .slot_hotkeys
        .iter()
        .chain([&config.next_hotkey, &config.prev_hotkey])
        .filter(|s| !s.is_empty());
    for s in all {
        let id = parse(s)?.id();
        if let Some((_, other)) = seen.iter().find(|(i, _)| *i == id) {
            return Err(format!("Atalho repetido: \"{s}\" e \"{other}\""));
        }
        seen.push((id, s));
    }
    Ok(())
}

fn bindings_for(config: &Config) -> Vec<(String, Shortcut, Action)> {
    let slots = config.slot_hotkeys.iter().enumerate().map(|(i, s)| (s, Action::Slot(i)));
    let nav = [(&config.next_hotkey, Action::Next), (&config.prev_hotkey, Action::Prev)];
    slots
        .chain(nav)
        .filter_map(|(s, action)| parse(s).ok().map(|sc| (s.clone(), sc, action)))
        .collect()
}

/// Registra (ou libera) os atalhos globais. Não pode ser chamado na thread
/// principal nem com o estado travado: o plugin despacha para a thread principal.
pub fn apply(app: &AppHandle, active: bool) {
    let wanted = {
        let st = app.state::<AppState>();
        let s = st.0.lock().unwrap();
        if active { bindings_for(&s.config) } else { Vec::new() }
    };
    let gs = app.global_shortcut();
    if let Err(e) = gs.unregister_all() {
        eprintln!("falha ao liberar atalhos: {e}");
    }
    let mut registered = Vec::new();
    let mut errors = Vec::new();
    for (name, sc, action) in wanted {
        match gs.register(sc) {
            Ok(()) => registered.push((sc.id(), action)),
            Err(e) => {
                eprintln!("falha ao registrar atalho {name}: {e}");
                errors.push(name);
            }
        }
    }
    let errors_changed = {
        let st = app.state::<AppState>();
        let mut s = st.0.lock().unwrap();
        s.bindings = registered;
        s.hotkeys_active = active;
        s.hotkeys_dirty = false;
        // Sem atalhos ativos não há o que reportar; mantém o último resultado.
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
        let s = st.0.lock().unwrap();
        let Some(action) = s.bindings.iter().find(|(id, _)| *id == shortcut.id()).map(|(_, a)| *a) else {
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
        let mut s = st.0.lock().unwrap();
        s.hotkeys_paused = paused;
        s.hotkeys_dirty = true;
    }
    crate::state::emit_snapshot(app);
}

/// Foca uma janela e já atualiza o foco conhecido (sem esperar o próximo tick).
pub fn focus(app: &AppHandle, id: u64) -> bool {
    let ok = platform::focus(id);
    if ok {
        app.state::<AppState>().0.lock().unwrap().foreground = Some(id);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_codes_recorded_by_the_ui() {
        for s in ["F1", "F8", "KeyA", "Digit1", "Numpad3", "Tab", "Backquote", "Control+F1", "Alt+Shift+KeyQ", "Super+Digit2"] {
            assert!(parse(s).is_ok(), "{s}");
        }
    }

    #[test]
    fn rejects_duplicates() {
        let mut c = Config::default();
        c.next_hotkey = "F3".into();
        assert!(validate(&c).unwrap_err().contains("repetido"));
    }
}
