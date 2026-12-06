mod autostart;
mod commands;
mod config;
mod hotkeys;
mod overlay;
mod platform;
mod portable;
mod state;
mod tray;
mod turns;
mod watcher;

use std::time::{Duration, Instant};
use tauri::{Manager, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

pub fn run() {
    tauri::Builder::default()
        // Precisa ser o primeiro plugin: uma segunda cópia só mostra a janela da primeira.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        hotkeys::on_shortcut(app, shortcut);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![autostart::MINIMIZED_ARG]),
        ))
        .setup(|app| {
            let portable = portable::data_dir();
            let data_dir = match &portable {
                Some(dir) => dir.clone(),
                None => app.path().app_config_dir()?,
            };
            let path = data_dir.join("config.json");
            let config = config::load(&path);
            let launch_at_login = config.launch_at_login;
            app.manage(state::AppState::new(config, path, portable.is_some()));

            // As janelas são criadas aqui (e não pelo tauri.conf.json) para que,
            // no modo portátil, o cache do WebView também fique na pasta dados/.
            for cfg in app.config().app.windows.clone() {
                let mut builder = WebviewWindowBuilder::from_config(app.handle(), &cfg)?;
                if let Some(dir) = &portable {
                    builder = builder.data_directory(dir.join("webview"));
                }
                builder.build()?;
            }
            if let Err(e) = autostart::apply(app.handle(), launch_at_login) {
                eprintln!("{e}");
            }
            // Iniciado junto com o sistema: fica só na bandeja.
            if !std::env::args().any(|a| a == autostart::MINIMIZED_ARG) {
                tray::show_main(app.handle());
            }
            overlay::restore_position(app.handle());
            tray::create(app.handle())?;
            turns::start(app.handle().clone());
            watcher::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Fechar a janela só esconde; o app continua na bandeja.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Moved(pos) if window.label() == overlay::LABEL && pos.x > -30000 => {
                let st = window.state::<state::AppState>();
                let mut s = st.0.lock().unwrap();
                s.config.overlay_position = Some((pos.x, pos.y));
                s.overlay_save_at = Some(Instant::now() + Duration::from_secs(1));
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::focus_account,
            commands::set_order,
            commands::set_initiative,
            commands::set_sort_mode,
            commands::update_settings,
            commands::suspend_hotkeys,
            commands::set_hotkeys_paused,
            commands::set_overlay_visible,
            commands::reset_overlay_position,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app");
}
