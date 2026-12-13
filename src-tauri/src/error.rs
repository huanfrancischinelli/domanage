use serde::Serialize;

/// Errors returned to the UI as codes; the UI translates them.
#[derive(Debug, Serialize)]
#[serde(
    tag = "code",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AppError {
    InvalidHotkey { hotkey: String },
    DuplicateHotkey { first: String, second: String },
    NoProcessNames,
    Autostart { detail: String },
    Update { detail: String },
}

pub type AppResult<T> = Result<T, AppError>;
