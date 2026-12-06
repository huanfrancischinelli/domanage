use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortMode {
    /// Ordem definida arrastando na lista.
    #[default]
    Manual,
    /// Maior iniciativa (informada pelo usuário) primeiro.
    Initiative,
    /// Ordem aprendida pela sequência de turnos no combate.
    Combat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyScope {
    /// Atalhos só ficam registrados enquanto uma janela do Dofus está em foco.
    DofusFocused,
    /// Atalhos ficam reservados para o app o tempo todo (exclusivos).
    #[default]
    Always,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// Ordem dos personagens (chave = nome do personagem).
    pub order: Vec<String>,
    pub initiative: HashMap<String, u32>,
    pub sort_mode: SortMode,
    /// Atalho de cada posição (índice 0 = 1ª conta). String vazia = sem atalho.
    pub slot_hotkeys: Vec<String>,
    pub next_hotkey: String,
    pub prev_hotkey: String,
    pub hotkey_scope: HotkeyScope,
    pub auto_focus_turn: bool,
    /// Nomes de processo do cliente (sem extensão, sem diferenciar maiúsculas).
    pub process_names: Vec<String>,
    pub show_overlay: bool,
    pub overlay_vertical: bool,
    /// 0.3 a 1.0
    pub overlay_opacity: f64,
    /// Posição física (pixels) da barra flutuante; None = topo da tela principal.
    pub overlay_position: Option<(i32, i32)>,
    pub launch_at_login: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            initiative: HashMap::new(),
            sort_mode: SortMode::Manual,
            slot_hotkeys: (1..=8).map(|i| format!("F{i}")).collect(),
            next_hotkey: String::new(),
            prev_hotkey: String::new(),
            hotkey_scope: HotkeyScope::Always,
            auto_focus_turn: false,
            process_names: vec!["Dofus".into()],
            show_overlay: true,
            overlay_vertical: false,
            overlay_opacity: 0.92,
            overlay_position: None,
            launch_at_login: false,
        }
    }
}

pub fn load(path: &Path) -> Config {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, config: &Config) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    match serde_json::to_string_pretty(config) {
        Ok(json) => {
            if let Err(e) = fs::write(path, json) {
                eprintln!("falha ao salvar configuração: {e}");
            }
        }
        Err(e) => eprintln!("falha ao serializar configuração: {e}"),
    }
}
