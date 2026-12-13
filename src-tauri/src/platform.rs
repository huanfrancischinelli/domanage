//! Platform layer: list Dofus windows, know which one has focus, bring a
//! window to the front and listen for attention requests (turns).

#[derive(Clone, Debug)]
pub struct RawWindow {
    /// Window identifier (HWND on Windows, PID on macOS).
    pub id: u64,
    pub pid: u32,
    pub title: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Foreground {
    pub id: u64,
    pub pid: u32,
}

/// Called with the id of the window that requested attention.
pub type AttentionCallback = Box<dyn Fn(u64) + Send + Sync + 'static>;

/// Modifier keys held with an F key seen without `fn` (macOS).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FnMods {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub command: bool,
}

/// `(fkey 1-12, modifiers, pressed)` -> whether it is a hotkey (swallow it).
#[allow(dead_code)]
pub type FnKeyCallback = Box<dyn Fn(u8, FnMods, bool) -> bool + Send + Sync + 'static>;

/// Matches the executable name against the configured list (no extension, case-insensitive).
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

/// Only macOS needs a permission (Accessibility) to read and focus windows.
#[cfg(not(target_os = "macos"))]
pub fn accessibility_granted() -> bool {
    true
}
#[cfg(not(target_os = "macos"))]
pub fn request_accessibility() -> bool {
    true
}
#[cfg(not(target_os = "macos"))]
pub fn open_accessibility_settings() {}
/// Only Mac keyboards need `fn` for the F keys; elsewhere there is nothing to do.
#[cfg(not(target_os = "macos"))]
pub fn start_fn_key_tap(_cb: FnKeyCallback) -> bool {
    false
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
