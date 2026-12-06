//! Modo portátil: se existir um arquivo `portable.txt` ao lado do executável,
//! a configuração e o cache ficam na pasta `dados/` ao lado dele, e nada é
//! gravado na pasta do usuário (exceto "iniciar com o sistema", se ligado).

use std::path::PathBuf;

pub const MARKER: &str = "portable.txt";

/// Pasta de dados do modo portátil, ou None na versão instalada.
pub fn data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join(MARKER).is_file().then(|| dir.join("dados"))
}
