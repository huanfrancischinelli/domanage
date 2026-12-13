import type { Messages } from "./en";

export const it: Messages = {
  "app.title": "Account",
  "app.settings": "Impostazioni",
  "app.loading": "Caricamento…",
  "app.trayHint": "Chiudendo questa finestra l'app resta nell'area di notifica.",

  "sort.label": "Ordine",
  "sort.manual": "Manuale",
  "sort.initiative": "Iniziativa",
  "sort.combat": "Combattimento",
  "sort.hint.manual": "Trascina gli account per stabilirne l'ordine.",
  "sort.hint.initiative": "Ordinati in base all'iniziativa inserita, dalla più alta.",
  "sort.hint.combat":
    "L'ordine viene appreso automaticamente dall'ordine dei turni in combattimento. Puoi comunque trascinare.",
  "sort.hint.combatUnavailable": "L'apprendimento in combattimento non è ancora disponibile su questo sistema.",

  "permission.title": "Consenti Domanage in Accessibilità",
  "permission.body":
    "macOS ha bisogno di questa autorizzazione perché Domanage legga i nomi dei personaggi e passi da una finestra di Dofus all'altra. Attiva Domanage in Impostazioni di Sistema → Privacy e sicurezza → Accessibilità.",
  "permission.open": "Apri Impostazioni di Sistema",

  "empty.title": "Nessuna finestra di Dofus trovata.",
  "empty.body":
    "Apri i client del gioco: compariranno qui automaticamente. Altrimenti controlla il nome del processo nelle impostazioni (attuale: {names}).",

  "account.connecting": "Connessione…",
  "account.focus": "Passa a questo account",
  "account.turnBadge": "turno",
  "account.initiative": "Iniziativa",
  "account.initiativeOf": "Iniziativa di {name}",

  "hotkeys.conflict":
    "Impossibile riservare {keys}: un altro programma usa già quel tasto. Chiudilo o scegli un'altra scorciatoia nelle impostazioni.",
  "hotkeys.paused": "Scorciatoie in pausa: i tasti funzionano normalmente negli altri programmi.",
  "hotkeys.activeExclusive": "Scorciatoie attive ed esclusive di Domanage.",
  "hotkeys.activeFocused": "Scorciatoie attive mentre una finestra di Dofus è in primo piano.",
  "hotkeys.pause": "Pausa",
  "hotkeys.resume": "Riprendi",

  "overlay.show": "Mostra barra fluttuante",
  "overlay.hide": "Nascondi barra fluttuante",
  "overlay.drag": "Trascina per spostare",
  "overlay.turnOf": "Turno di {name}",

  "settings.language": "Lingua",
  "settings.languageAuto": "Sistema",
  "settings.slotHotkeys": "Scorciatoie degli account",
  "settings.account": "Account {n}",
  "settings.navigation": "Navigazione",
  "settings.next": "Account successivo",
  "settings.prev": "Account precedente",
  "settings.scope": "Quando funzionano le scorciatoie",
  "settings.scopeAlways": "Sempre, esclusive di Domanage",
  "settings.recommended": "(consigliato)",
  "settings.scopeAlwaysHint":
    "Finché l'app è aperta, questi tasti non arrivano a nessun altro programma. Usa «Pausa» per liberarli temporaneamente.",
  "settings.scopeFocused": "Solo quando una finestra di Dofus è in primo piano",
  "settings.turns": "Turni",
  "settings.autoFocus": "Passa automaticamente all'account quando inizia il suo turno",
  "settings.turnHint":
    "Attiva in Dofus la notifica di inizio turno: l'app rileva quando la finestra lampeggia.",
  "settings.turnUnavailable": "Il rilevamento dei turni non è ancora disponibile su questo sistema.",
  "settings.overlay": "Barra fluttuante",
  "settings.overlayShow": "Mostra la barra sempre in primo piano quando ci sono account aperti",
  "settings.overlayVertical": "Barra verticale",
  "settings.overlayOpacity": "Opacità: {value}%",
  "settings.overlayReset": "Riporta la barra in cima allo schermo",
  "settings.system": "Sistema",
  "settings.launchAtLogin": "Avvia all'accensione (ridotta nell'area di notifica)",
  "settings.advanced": "Avanzate",
  "settings.processNames": "Nomi del processo del gioco (separati da virgole)",
  "settings.portable": "Modalità portatile.",
  "settings.configPath": "Impostazioni salvate in",
  "settings.cancel": "Annulla",
  "settings.save": "Salva",

  "hotkey.press": "premi un tasto…",
  "hotkey.help": "Clicca e premi il tasto. Backspace cancella, Esc annulla.",
  "hotkey.label": "Scorciatoia: {name}",

  "error.invalidHotkey": "Scorciatoia non valida: {hotkey}",
  "error.duplicateHotkey": "Scorciatoia ripetuta: {first} e {second}",
  "error.noProcessNames": "Indica almeno un nome di processo.",
  "error.autostart": "Impossibile modificare l'avvio automatico: {detail}",
  "error.unknown": "Qualcosa è andato storto: {detail}",

  "update.available": "È disponibile la versione {version}.",
  "update.install": "Aggiorna e riavvia",
  "update.installing": "Aggiornamento…",
  "update.download": "Scarica",
  "settings.updates": "Aggiornamenti",
  "settings.checkUpdates": "Cerca aggiornamenti automaticamente",
  "settings.checkNow": "Controlla ora",
  "settings.checking": "Controllo…",
  "settings.upToDate": "Hai l'ultima versione ({version}).",
  "settings.version": "Versione {version}",
  "settings.openLogs": "Apri la cartella dei log",
  "error.update": "Impossibile aggiornare: {detail}",
};
