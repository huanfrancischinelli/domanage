use serde::Serialize;
use std::{path::PathBuf, sync::Mutex, time::Instant};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::{self, Config, SortMode};
use crate::platform::RawWindow;
use crate::turns::TurnLearner;

/// Uma janela de cliente do Dofus aberta.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWindow {
    pub id: u64,
    pub pid: u32,
    pub title: String,
    pub character: Option<String>,
    pub class: Option<String>,
}

impl GameWindow {
    pub fn from_raw(raw: RawWindow) -> Self {
        let (character, class) = parse_title(&raw.title);
        Self { id: raw.id, pid: raw.pid, title: raw.title, character, class }
    }

    /// Chave estável: o nome do personagem ou, antes do login, o PID.
    pub fn key(&self) -> String {
        match &self.character {
            Some(c) => c.clone(),
            None => format!("pid:{}", self.pid),
        }
    }
}

/// Título do Dofus 3 logado: "Personagem - Classe - versão - Release".
pub fn parse_title(title: &str) -> (Option<String>, Option<String>) {
    let parts: Vec<&str> = title.split(" - ").map(str::trim).collect();
    if parts.len() < 2 || parts[0].is_empty() || parts[0].eq_ignore_ascii_case("dofus") {
        return (None, None);
    }
    let class = parts
        .get(1)
        .filter(|c| !c.is_empty() && !c.starts_with(|ch: char| ch.is_ascii_digit()))
        .map(|c| c.to_string());
    (Some(parts[0].to_string()), class)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: u64,
    pub key: String,
    pub character: Option<String>,
    pub class: Option<String>,
    pub title: String,
    pub slot: usize,
    pub hotkey: Option<String>,
    pub initiative: Option<u32>,
    pub focused: bool,
    /// É a vez desta conta no combate (última janela que pediu atenção).
    pub turn: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub os: &'static str,
    pub turn_detection: bool,
    pub portable: bool,
    pub config_path: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub accounts: Vec<AccountView>,
    pub config: Config,
    pub capabilities: Capabilities,
    pub hotkeys: HotkeyStatus,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStatus {
    /// Pausado pelo usuário: as teclas voltam para o sistema.
    pub paused: bool,
    /// Atalhos que o sistema recusou (geralmente já reservados por outro programa).
    pub errors: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Slot(usize),
    Next,
    Prev,
}

pub struct Inner {
    pub config: Config,
    pub config_path: PathBuf,
    pub windows: Vec<GameWindow>,
    pub foreground: Option<u64>,
    pub learner: TurnLearner,
    /// Atalhos atualmente registrados (id do atalho -> ação).
    pub bindings: Vec<(u32, Action)>,
    pub hotkeys_active: bool,
    /// Força o watcher a registrar os atalhos de novo (config mudou).
    pub hotkeys_dirty: bool,
    /// Suspenso enquanto o usuário grava um atalho na tela de configurações.
    pub hotkeys_suspended: bool,
    pub hotkeys_paused: bool,
    pub hotkey_errors: Vec<String>,
    pub turn_detection: bool,
    pub portable: bool,
    /// Conta da vez (janela que pediu atenção por último) e quando.
    pub turn: Option<(u64, Instant)>,
    /// Salvar a posição da barra quando ela parar de se mover.
    pub overlay_save_at: Option<Instant>,
}

pub struct AppState(pub Mutex<Inner>);

impl AppState {
    pub fn new(config: Config, config_path: PathBuf, portable: bool) -> Self {
        Self(Mutex::new(Inner {
            config,
            config_path,
            windows: Vec::new(),
            foreground: None,
            learner: TurnLearner::default(),
            bindings: Vec::new(),
            hotkeys_active: false,
            hotkeys_dirty: true,
            hotkeys_suspended: false,
            hotkeys_paused: false,
            hotkey_errors: Vec::new(),
            turn_detection: false,
            portable,
            turn: None,
            overlay_save_at: None,
        }))
    }
}

impl Inner {
    /// Janelas abertas na ordem em que recebem as posições (F1, F2, ...).
    pub fn ordered(&self) -> Vec<GameWindow> {
        let pos = |k: &str| self.config.order.iter().position(|o| o == k).unwrap_or(usize::MAX);
        let mut v = self.windows.clone();
        match self.config.sort_mode {
            SortMode::Initiative => v.sort_by_key(|w| {
                let k = w.key();
                let ini = self.config.initiative.get(&k).copied().unwrap_or(0);
                (std::cmp::Reverse(ini), pos(&k), w.pid)
            }),
            SortMode::Manual | SortMode::Combat => v.sort_by_key(|w| (pos(&w.key()), w.pid)),
        }
        v
    }

    pub fn accounts(&self) -> Vec<AccountView> {
        self.ordered()
            .into_iter()
            .enumerate()
            .map(|(slot, w)| {
                let key = w.key();
                AccountView {
                    id: w.id,
                    initiative: self.config.initiative.get(&key).copied(),
                    hotkey: self
                        .config
                        .slot_hotkeys
                        .get(slot)
                        .filter(|h| !h.is_empty())
                        .cloned(),
                    focused: self.foreground == Some(w.id),
                    turn: self.turn.is_some_and(|(id, _)| id == w.id),
                    key,
                    character: w.character,
                    class: w.class,
                    title: w.title,
                    slot,
                }
            })
            .collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            accounts: self.accounts(),
            config: self.config.clone(),
            capabilities: Capabilities {
                os: std::env::consts::OS,
                turn_detection: self.turn_detection,
                portable: self.portable,
                config_path: self.config_path.display().to_string(),
            },
            hotkeys: HotkeyStatus {
                paused: self.hotkeys_paused,
                errors: self.hotkey_errors.clone(),
            },
        }
    }

    /// Acrescenta ao fim da ordem os personagens vistos pela primeira vez.
    pub fn register_new_characters(&mut self) -> bool {
        let mut changed = false;
        for w in &self.windows {
            if let Some(c) = &w.character {
                if !self.config.order.contains(c) {
                    self.config.order.push(c.clone());
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn save(&self) {
        config::save(&self.config_path, &self.config);
    }
}

/// Envia o estado atual para a interface e atualiza o menu da bandeja.
pub fn emit_snapshot(app: &AppHandle) {
    let snap = app.state::<AppState>().0.lock().unwrap().snapshot();
    let _ = app.emit("snapshot", &snap);
    crate::tray::update(app, &snap.accounts, snap.hotkeys.paused, snap.config.show_overlay);
}

#[cfg(test)]
mod tests {
    use super::parse_title;

    #[test]
    fn parses_dofus3_titles() {
        assert_eq!(
            parse_title("Fulano-Iop - Iop - 3.1.15.12 - Release"),
            (Some("Fulano-Iop".into()), Some("Iop".into()))
        );
        assert_eq!(parse_title("Dofus"), (None, None));
        assert_eq!(parse_title("Dofus - 3.1.15.12"), (None, None));
        assert_eq!(parse_title("Nome - 3.1.15.12 - Release"), (Some("Nome".into()), None));
    }
}
