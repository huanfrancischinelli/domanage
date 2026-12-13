use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Wry,
};

use crate::hotkeys;
use crate::i18n::{t, Text};
use crate::state::{AccountView, AppState};

const TRAY_ID: &str = "main";
static LAST_MENU: Mutex<Option<Vec<String>>> = Mutex::new(None);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app, &[], false, false, "en")?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Domanage")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    // Dedicated tray icon: the simplified version, readable at 16–32 px.
    match Image::from_bytes(include_bytes!("../icons/tray.png")) {
        Ok(icon) => builder = builder.icon(icon),
        Err(_) => {
            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }
        }
    }
    builder.build(app)?;
    Ok(())
}

fn label(a: &AccountView, locale: &str) -> String {
    let name = a
        .character
        .clone()
        .unwrap_or_else(|| t(locale, Text::Connecting).into());
    match &a.hotkey {
        Some(h) => format!("{name}\t{}", hotkeys::pretty(h)),
        None => name,
    }
}

fn build_menu(
    app: &AppHandle,
    accounts: &[AccountView],
    paused: bool,
    overlay: bool,
    locale: &str,
) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let menu = Menu::new(app)?;
    for a in accounts {
        menu.append(&item(&format!("focus:{}", a.id), &label(a, locale))?)?;
    }
    if !accounts.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    let pause = if paused {
        Text::ResumeHotkeys
    } else {
        Text::PauseHotkeys
    };
    menu.append(&item("toggle-pause", t(locale, pause))?)?;
    let bar = if overlay {
        Text::HideOverlay
    } else {
        Text::ShowOverlay
    };
    menu.append(&item("toggle-overlay", t(locale, bar))?)?;
    menu.append(&item("show", t(locale, Text::OpenApp))?)?;
    menu.append(&item("quit", t(locale, Text::Quit))?)?;
    Ok(menu)
}

/// Rebuilds the menu only when its content changes (not on every focus change).
pub fn update(
    app: &AppHandle,
    accounts: &[AccountView],
    paused: bool,
    overlay: bool,
    locale: &str,
) {
    let mut sig: Vec<String> = accounts
        .iter()
        .map(|a| format!("{}|{}", a.id, label(a, locale)))
        .collect();
    sig.push(format!("paused={paused} overlay={overlay} locale={locale}"));
    {
        let mut last = LAST_MENU.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref() == Some(&sig) {
            return;
        }
        *last = Some(sig);
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        match build_menu(app, accounts, paused, overlay, locale) {
            Ok(menu) => {
                let _ = tray.set_menu(Some(menu));
            }
            Err(e) => log::error!("failed to build tray menu: {e}"),
        }
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "show" => show_main(app),
        "toggle-pause" => {
            let paused = app.state::<AppState>().lock().hotkeys_paused;
            hotkeys::set_paused(app, !paused);
        }
        "toggle-overlay" => {
            {
                let st = app.state::<AppState>();
                let mut s = st.lock();
                s.config.show_overlay = !s.config.show_overlay;
                s.save();
            }
            crate::state::emit_snapshot(app);
        }
        "quit" => app.exit(0),
        _ => {
            if let Some(win) = id
                .strip_prefix("focus:")
                .and_then(|n| n.parse::<u64>().ok())
            {
                hotkeys::focus(app, win);
            }
        }
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
