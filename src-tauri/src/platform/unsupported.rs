//! Unsupported platform: the app opens but finds no windows.

use super::{AttentionCallback, Foreground, RawWindow};

pub fn list_windows(_process_names: &[String]) -> Vec<RawWindow> {
    Vec::new()
}

pub fn foreground() -> Option<Foreground> {
    None
}

pub fn focus(_id: u64) -> bool {
    false
}

pub fn start_attention_listener(_cb: AttentionCallback) -> bool {
    false
}
