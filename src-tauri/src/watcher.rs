use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

use crate::config::HotkeyScope;
use crate::state::{self, AccountView, AppState, GameWindow};
use crate::{hotkeys, overlay, platform};

const TICK: Duration = Duration::from_millis(150);
/// A lista de janelas é varrida a cada N ticks (~0,9 s); o foco, a cada tick.
const SCAN_EVERY: u32 = 6;
/// Com atalhos recusados pelo sistema, tenta reservá-los de novo (~3 s).
const RETRY_EVERY: u32 = 20;
/// Sem novo pedido de atenção nesse tempo, o indicador de turno some.
const TURN_TIMEOUT: Duration = Duration::from_secs(90);

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let me = std::process::id();
        let mut tick: u32 = 0;
        let mut last: Option<Vec<AccountView>> = None;
        let mut overlay_visible = false;
        loop {
            let fg = platform::foreground();
            let (changed, want, need_apply, overlay_want) = {
                let st = app.state::<AppState>();
                let mut s = st.0.lock().unwrap();
                if tick % SCAN_EVERY == 0 {
                    s.windows = platform::list_windows(&s.config.process_names)
                        .into_iter()
                        .map(GameWindow::from_raw)
                        .collect();
                    if s.register_new_characters() {
                        s.save();
                    }
                }
                // O foco no próprio organizador (janela ou barra) não conta:
                // mantém o último foco conhecido para o próximo/anterior.
                match fg {
                    Some(f) if f.pid == me => {}
                    other => s.foreground = other.map(|f| f.id),
                }
                if s.turn.is_some_and(|(_, at)| at.elapsed() > TURN_TIMEOUT) {
                    s.turn = None;
                }
                if s.overlay_save_at.is_some_and(|t| Instant::now() >= t) {
                    s.overlay_save_at = None;
                    s.save();
                }
                let accounts = s.accounts();
                let changed = last.as_ref() != Some(&accounts);
                if changed {
                    last = Some(accounts);
                }
                let fg_is_game = fg.is_some_and(|f| s.windows.iter().any(|w| w.id == f.id));
                let want = !s.hotkeys_suspended
                    && !s.hotkeys_paused
                    && match s.config.hotkey_scope {
                        HotkeyScope::Always => true,
                        HotkeyScope::DofusFocused => fg_is_game,
                    };
                let retry = want && !s.hotkey_errors.is_empty() && tick % RETRY_EVERY == 0;
                let overlay_want = s.config.show_overlay && !s.windows.is_empty();
                (changed, want, want != s.hotkeys_active || s.hotkeys_dirty || retry, overlay_want)
            };
            if need_apply {
                hotkeys::apply(&app, want);
            }
            if changed {
                state::emit_snapshot(&app);
            }
            if overlay_want != overlay_visible {
                overlay::set_visible(&app, overlay_want);
                overlay_visible = overlay_want;
            }
            tick = tick.wrapping_add(1);
            thread::sleep(TICK);
        }
    });
}
