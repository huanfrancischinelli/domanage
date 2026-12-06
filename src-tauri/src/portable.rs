//! Portable mode: if a `portable.txt` file sits next to the executable, the
//! config and cache live in the `data/` folder next to it, and nothing is
//! written to the user profile (except "launch at login", if enabled).

use std::path::PathBuf;

pub const MARKER: &str = "portable.txt";

/// Data folder in portable mode, or None for the installed version.
pub fn data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join(MARKER).is_file().then(|| dir.join("data"))
}
