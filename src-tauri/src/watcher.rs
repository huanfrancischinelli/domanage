use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

use crate::config::HotkeyScope;
use crate::state::{self, AccountView, AppState, GameWindow};
use crate::{hotkeys, overlay, platform};

const TICK: Duration = Duration::from_millis(150);
/// The window list is scanned every N ticks (~0.9 s); focus on every tick.
const SCAN_EVERY: u32 = 6;
/// If the system refused hotkeys, try to reserve them again (~3 s).
const RETRY_EVERY: u32 = 20;
/// With no new attention request for this long, the turn indicator goes away.
const TURN_TIMEOUT: Duration = Duration::from_secs(90);

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let me = std::process::id();
        let mut tick: u32 = 0;
        let mut last: Option<Vec<AccountView>> = None;
        let mut overlay_visible = false;
        loop {
            let step = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_tick(&app, me, tick, &mut last, &mut overlay_visible)
            }));
            if step.is_err() {
                log::error!("watcher tick panicked; continuing");
            }
            tick = tick.wrapping_add(1);
            thread::sleep(TICK);
        }
    });
}

fn run_tick(
    app: &AppHandle,
    me: u32,
    tick: u32,
    last: &mut Option<Vec<AccountView>>,
    overlay_visible: &mut bool,
) {
    let fg = platform::foreground();
    let scanned = if tick.is_multiple_of(SCAN_EVERY) {
        let names = app.state::<AppState>().lock().config.process_names.clone();
        Some((
            platform::list_windows(&names),
            platform::accessibility_granted(),
        ))
    } else {
        None
    };
    // macOS: the F-row without fn needs Accessibility; start once it is granted.
    if scanned
        .as_ref()
        .is_some_and(|(_, accessibility)| *accessibility)
    {
        hotkeys::start_fn_keys(app);
    }
    let (changed, want, need_apply, overlay_want) = {
        let st = app.state::<AppState>();
        let mut s = st.lock();
        let mut permission_changed = false;
        if let Some((raw, accessibility)) = scanned {
            permission_changed = s.accessibility != accessibility;
            s.accessibility = accessibility;
            let windows: Vec<GameWindow> = raw.into_iter().map(GameWindow::from_raw).collect();
            if windows != s.windows {
                let names: Vec<String> = windows.iter().map(|w| w.key()).collect();
                log::info!("game windows: {names:?}");
            }
            s.windows = windows;
            if s.register_new_characters() {
                s.save();
            }
        }
        // Focus on the app itself (window or bar) does not count:
        // keep the last known focus for next/previous.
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
        let changed = permission_changed || last.as_ref() != Some(&accounts);
        if changed {
            *last = Some(accounts);
        }
        let fg_is_game = fg.is_some_and(|f| s.windows.iter().any(|w| w.id == f.id));
        let want = !s.hotkeys_suspended
            && !s.hotkeys_paused
            && match s.config.hotkey_scope {
                HotkeyScope::Always => true,
                HotkeyScope::DofusFocused => fg_is_game,
            };
        let retry = want && !s.hotkey_errors.is_empty() && tick.is_multiple_of(RETRY_EVERY);
        let overlay_want = s.config.show_overlay && !s.windows.is_empty();
        (
            changed,
            want,
            want != s.hotkeys_active || s.hotkeys_dirty || retry,
            overlay_want,
        )
    };
    if need_apply {
        hotkeys::apply(app, want);
    }
    if changed {
        state::emit_snapshot(app);
    }
    if overlay_want != *overlay_visible {
        overlay::set_visible(app, overlay_want);
        *overlay_visible = overlay_want;
    }
}
