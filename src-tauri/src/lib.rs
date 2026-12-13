mod autostart;
mod commands;
mod config;
mod error;
mod hotkeys;
mod i18n;
mod logging;
mod overlay;
mod platform;
mod portable;
mod state;
mod tray;
mod turns;
mod updater;
mod watcher;

use std::time::{Duration, Instant};
use tauri::{Manager, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

/// Identifier used before the app was renamed to Domanage.
const LEGACY_ID: &str = "dev.local.organizador-contas";

pub fn run() {
    logging::log_panics();
    let portable_dir = portable::data_dir();
    tauri::Builder::default()
        // Must be the first plugin: a second copy only brings up the first one's window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        .plugin(logging::plugin(portable_dir.as_deref()))
        .plugin(tauri_plugin_updater::Builder::new().build())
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
            // Before the rename the app used another identifier: migrate its config.
            let legacy = data_dir
                .parent()
                .map(|p| p.join(LEGACY_ID).join("config.json"));
            let config = config::load(
                &path,
                if portable.is_some() {
                    None
                } else {
                    legacy.as_deref()
                },
            );
            let launch_at_login = config.launch_at_login;
            app.manage(state::AppState::new(config, path, portable.is_some()));
            // macOS shows its permission dialog the first time; afterwards
            // the app shows a banner until the permission is granted.
            let granted = platform::request_accessibility();
            app.state::<state::AppState>().lock().accessibility = granted;
            log::info!(
                "Domanage {} on {} {} (portable: {}, accessibility: {granted})",
                app.package_info().version,
                std::env::consts::OS,
                std::env::consts::ARCH,
                portable.is_some()
            );

            // Windows are created here (not by tauri.conf.json) so that, in
            // portable mode, the WebView cache also lives in the data/ folder.
            for cfg in app.config().app.windows.clone() {
                let mut builder = WebviewWindowBuilder::from_config(app.handle(), &cfg)?;
                if let Some(dir) = &portable {
                    builder = builder.data_directory(dir.join("webview"));
                }
                builder.build()?;
            }
            if let Err(e) = autostart::apply(app.handle(), launch_at_login) {
                log::warn!("launch at login: {e:?}");
            }
            // Started at login: stay in the tray only.
            if !std::env::args().any(|a| a == autostart::MINIMIZED_ARG) {
                tray::show_main(app.handle());
            }
            overlay::restore_position(app.handle());
            tray::create(app.handle())?;
            turns::start(app.handle().clone());
            watcher::start(app.handle().clone());
            updater::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing the window only hides it; the app keeps running in the tray.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::Moved(pos) if window.label() == overlay::LABEL && pos.x > -30000 => {
                let st = window.state::<state::AppState>();
                let mut s = st.lock();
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
            commands::set_language,
            commands::update_settings,
            commands::suspend_hotkeys,
            commands::set_hotkeys_paused,
            commands::set_overlay_visible,
            commands::reset_overlay_position,
            commands::open_accessibility_settings,
            commands::open_logs_folder,
            commands::check_update,
            commands::install_update,
            commands::open_releases_page,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the app");
}
