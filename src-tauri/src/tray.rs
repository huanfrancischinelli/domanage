use std::sync::Mutex;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Wry,
};

use crate::hotkeys;
use crate::state::AccountView;

const TRAY_ID: &str = "main";
static LAST_MENU: Mutex<Option<Vec<String>>> = Mutex::new(None);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app, &[], false, false)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Organizador de Contas")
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
    // Ícone próprio para a bandeja: a versão simplificada, legível em 16–32 px.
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

fn label(a: &AccountView) -> String {
    let name = a.character.clone().unwrap_or_else(|| "(conectando…)".into());
    match &a.hotkey {
        Some(h) => format!("{name}\t{h}"),
        None => name,
    }
}

fn build_menu(app: &AppHandle, accounts: &[AccountView], paused: bool, overlay: bool) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::new(app)?;
    for a in accounts {
        menu.append(&MenuItem::with_id(app, format!("focus:{}", a.id), label(a), true, None::<&str>)?)?;
    }
    if !accounts.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    let pause_label = if paused { "Retomar atalhos" } else { "Pausar atalhos" };
    menu.append(&MenuItem::with_id(app, "toggle-pause", pause_label, true, None::<&str>)?)?;
    let overlay_label = if overlay { "Ocultar barra flutuante" } else { "Mostrar barra flutuante" };
    menu.append(&MenuItem::with_id(app, "toggle-overlay", overlay_label, true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "show", "Abrir organizador", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?)?;
    Ok(menu)
}

/// Reconstrói o menu só quando a lista muda (não a cada troca de foco).
pub fn update(app: &AppHandle, accounts: &[AccountView], paused: bool, overlay: bool) {
    let mut sig: Vec<String> = accounts.iter().map(|a| format!("{}|{}", a.id, label(a))).collect();
    sig.push(format!("paused={paused} overlay={overlay}"));
    {
        let mut last = LAST_MENU.lock().unwrap();
        if last.as_ref() == Some(&sig) {
            return;
        }
        *last = Some(sig);
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        match build_menu(app, accounts, paused, overlay) {
            Ok(menu) => {
                let _ = tray.set_menu(Some(menu));
            }
            Err(e) => eprintln!("falha ao montar menu da bandeja: {e}"),
        }
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "show" => show_main(app),
        "toggle-pause" => {
            let paused = app.state::<crate::state::AppState>().0.lock().unwrap().hotkeys_paused;
            hotkeys::set_paused(app, !paused);
        }
        "toggle-overlay" => {
            let st = app.state::<crate::state::AppState>();
            {
                let mut s = st.0.lock().unwrap();
                s.config.show_overlay = !s.config.show_overlay;
                s.save();
            }
            crate::state::emit_snapshot(app);
        }
        "quit" => app.exit(0),
        _ => {
            if let Some(win) = id.strip_prefix("focus:").and_then(|n| n.parse::<u64>().ok()) {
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
