use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// Argumento passado quando o sistema abre o app no login.
pub const MINIMIZED_ARG: &str = "--minimized";

/// Liga ou desliga a abertura junto com o sistema (só mexe se mudou).
pub fn apply(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let al = app.autolaunch();
    if al.is_enabled().unwrap_or(false) == enabled {
        return Ok(());
    }
    let res = if enabled { al.enable() } else { al.disable() };
    res.map_err(|e| format!("Não foi possível alterar a inicialização com o sistema: {e}"))
}
