//! Camada de plataforma: listar janelas do Dofus, saber qual está em foco,
//! trazer uma janela para frente e escutar pedidos de atenção (turno).

#[derive(Clone, Debug)]
pub struct RawWindow {
    /// Identificador da janela (HWND no Windows, PID no macOS).
    pub id: u64,
    pub pid: u32,
    pub title: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Foreground {
    pub id: u64,
    pub pid: u32,
}

/// Chamado com o id da janela que pediu atenção.
pub type AttentionCallback = Box<dyn Fn(u64) + Send + Sync + 'static>;

/// Compara o nome do executável com a lista configurada (sem extensão, sem caixa).
#[allow(dead_code)]
pub fn matches_process(exe_name: &str, names: &[String]) -> bool {
    let stem = exe_name
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(exe_name)
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE");
    names.iter().any(|n| {
        let n = n.trim_end_matches(".exe").trim_end_matches(".EXE");
        n.eq_ignore_ascii_case(stem)
    })
}

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(any(windows, target_os = "macos")))]
mod unsupported;
#[cfg(not(any(windows, target_os = "macos")))]
pub use unsupported::*;
