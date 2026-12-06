//! Translations for the few texts drawn by the backend (tray menu).
//! Everything else is translated in the UI (src/locales).

pub enum Text {
    Connecting,
    PauseHotkeys,
    ResumeHotkeys,
    ShowOverlay,
    HideOverlay,
    OpenApp,
    Quit,
}

pub fn t(locale: &str, text: Text) -> &'static str {
    use Text::*;
    match (locale, text) {
        ("fr", Connecting) => "(connexion…)",
        ("fr", PauseHotkeys) => "Mettre les raccourcis en pause",
        ("fr", ResumeHotkeys) => "Réactiver les raccourcis",
        ("fr", ShowOverlay) => "Afficher la barre flottante",
        ("fr", HideOverlay) => "Masquer la barre flottante",
        ("fr", OpenApp) => "Ouvrir Domanage",
        ("fr", Quit) => "Quitter",

        ("es", Connecting) => "(conectando…)",
        ("es", PauseHotkeys) => "Pausar atajos",
        ("es", ResumeHotkeys) => "Reanudar atajos",
        ("es", ShowOverlay) => "Mostrar barra flotante",
        ("es", HideOverlay) => "Ocultar barra flotante",
        ("es", OpenApp) => "Abrir Domanage",
        ("es", Quit) => "Salir",

        ("pt", Connecting) => "(conectando…)",
        ("pt", PauseHotkeys) => "Pausar atalhos",
        ("pt", ResumeHotkeys) => "Retomar atalhos",
        ("pt", ShowOverlay) => "Mostrar barra flutuante",
        ("pt", HideOverlay) => "Ocultar barra flutuante",
        ("pt", OpenApp) => "Abrir Domanage",
        ("pt", Quit) => "Sair",

        ("de", Connecting) => "(verbinde…)",
        ("de", PauseHotkeys) => "Tastenkürzel pausieren",
        ("de", ResumeHotkeys) => "Tastenkürzel fortsetzen",
        ("de", ShowOverlay) => "Schwebende Leiste anzeigen",
        ("de", HideOverlay) => "Schwebende Leiste ausblenden",
        ("de", OpenApp) => "Domanage öffnen",
        ("de", Quit) => "Beenden",

        ("it", Connecting) => "(connessione…)",
        ("it", PauseHotkeys) => "Metti in pausa le scorciatoie",
        ("it", ResumeHotkeys) => "Riattiva le scorciatoie",
        ("it", ShowOverlay) => "Mostra barra fluttuante",
        ("it", HideOverlay) => "Nascondi barra fluttuante",
        ("it", OpenApp) => "Apri Domanage",
        ("it", Quit) => "Esci",

        (_, Connecting) => "(connecting…)",
        (_, PauseHotkeys) => "Pause hotkeys",
        (_, ResumeHotkeys) => "Resume hotkeys",
        (_, ShowOverlay) => "Show floating bar",
        (_, HideOverlay) => "Hide floating bar",
        (_, OpenApp) => "Open Domanage",
        (_, Quit) => "Quit",
    }
}
