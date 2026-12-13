import type { Messages } from "./en";

export const de: Messages = {
  "app.title": "Accounts",
  "app.settings": "Einstellungen",
  "app.loading": "Wird geladen…",
  "app.trayHint": "Wenn du dieses Fenster schließt, läuft die App im Infobereich weiter.",

  "sort.label": "Reihenfolge",
  "sort.manual": "Manuell",
  "sort.initiative": "Initiative",
  "sort.combat": "Kampf",
  "sort.hint.manual": "Ziehe die Accounts, um ihre Reihenfolge festzulegen.",
  "sort.hint.initiative": "Sortiert nach der eingegebenen Initiative, höchste zuerst.",
  "sort.hint.combat":
    "Die Reihenfolge wird automatisch aus der Zugreihenfolge im Kampf gelernt. Du kannst trotzdem ziehen.",
  "sort.hint.combatUnavailable": "Das Lernen im Kampf ist auf diesem System noch nicht verfügbar.",

  "permission.title": "Domanage unter Bedienungshilfen erlauben",
  "permission.body":
    "macOS braucht diese Berechtigung, damit Domanage die Charakternamen lesen und zwischen den Dofus-Fenstern wechseln kann. Aktiviere Domanage unter Systemeinstellungen → Datenschutz & Sicherheit → Bedienungshilfen.",
  "permission.open": "Systemeinstellungen öffnen",

  "empty.title": "Kein Dofus-Fenster gefunden.",
  "empty.body":
    "Öffne die Spielclients: Sie erscheinen hier automatisch. Falls nicht, prüfe den Prozessnamen in den Einstellungen (aktuell: {names}).",

  "account.connecting": "Verbinde…",
  "account.focus": "Zu diesem Account wechseln",
  "account.turnBadge": "Zug",
  "account.initiative": "Initiative",
  "account.initiativeOf": "Initiative von {name}",

  "hotkeys.conflict":
    "{keys} konnte nicht reserviert werden: Ein anderes Programm verwendet diese Taste bereits. Schließe es oder wähle in den Einstellungen ein anderes Tastenkürzel.",
  "hotkeys.paused": "Tastenkürzel pausiert: Die Tasten funktionieren in anderen Programmen normal.",
  "hotkeys.activeExclusive": "Tastenkürzel aktiv und exklusiv für Domanage.",
  "hotkeys.activeFocused": "Tastenkürzel aktiv, solange ein Dofus-Fenster im Vordergrund ist.",
  "hotkeys.pause": "Pausieren",
  "hotkeys.resume": "Fortsetzen",

  "overlay.show": "Schwebende Leiste anzeigen",
  "overlay.hide": "Schwebende Leiste ausblenden",
  "overlay.drag": "Zum Verschieben ziehen",
  "overlay.turnOf": "{name} ist am Zug",

  "settings.language": "Sprache",
  "settings.languageAuto": "System",
  "settings.slotHotkeys": "Tastenkürzel der Accounts",
  "settings.account": "Account {n}",
  "settings.navigation": "Navigation",
  "settings.next": "Nächster Account",
  "settings.prev": "Vorheriger Account",
  "settings.scope": "Wann die Tastenkürzel funktionieren",
  "settings.scopeAlways": "Immer, exklusiv für Domanage",
  "settings.recommended": "(empfohlen)",
  "settings.scopeAlwaysHint":
    "Solange die App geöffnet ist, erreichen diese Tasten kein anderes Programm. Mit „Pausieren“ gibst du sie vorübergehend frei.",
  "settings.scopeFocused": "Nur wenn ein Dofus-Fenster im Vordergrund ist",
  "settings.turns": "Züge",
  "settings.autoFocus": "Automatisch zum Account wechseln, wenn sein Zug beginnt",
  "settings.turnHint":
    "Aktiviere in Dofus die Benachrichtigung zum Zugbeginn: Die App erkennt, wenn das Fenster blinkt.",
  "settings.turnUnavailable": "Die Zugerkennung ist auf diesem System noch nicht verfügbar.",
  "settings.overlay": "Schwebende Leiste",
  "settings.overlayShow": "Leiste immer im Vordergrund anzeigen, solange Accounts geöffnet sind",
  "settings.overlayVertical": "Vertikale Leiste",
  "settings.overlayOpacity": "Deckkraft: {value} %",
  "settings.overlayReset": "Leiste an den oberen Bildschirmrand zurücksetzen",
  "settings.system": "System",
  "settings.launchAtLogin": "Beim Systemstart öffnen (minimiert im Infobereich)",
  "settings.advanced": "Erweitert",
  "settings.processNames": "Prozessnamen des Spiels (durch Kommas getrennt)",
  "settings.portable": "Portabler Modus.",
  "settings.configPath": "Einstellungen gespeichert in",
  "settings.cancel": "Abbrechen",
  "settings.save": "Speichern",

  "hotkey.press": "Taste drücken…",
  "hotkey.help": "Klicke und drücke die Taste. Rücktaste löscht, Esc bricht ab.",
  "hotkey.label": "Tastenkürzel: {name}",

  "error.invalidHotkey": "Ungültiges Tastenkürzel: {hotkey}",
  "error.duplicateHotkey": "Tastenkürzel doppelt belegt: {first} und {second}",
  "error.noProcessNames": "Gib mindestens einen Prozessnamen an.",
  "error.autostart": "Der Systemstart konnte nicht geändert werden: {detail}",
  "error.unknown": "Etwas ist schiefgelaufen: {detail}",

  "update.available": "Version {version} ist verfügbar.",
  "update.install": "Aktualisieren und neu starten",
  "update.installing": "Wird aktualisiert…",
  "update.download": "Herunterladen",
  "settings.updates": "Updates",
  "settings.checkUpdates": "Automatisch nach Updates suchen",
  "settings.checkNow": "Jetzt prüfen",
  "settings.checking": "Wird geprüft…",
  "settings.upToDate": "Du hast die neueste Version ({version}).",
  "settings.version": "Version {version}",
  "settings.openLogs": "Log-Ordner öffnen",
  "error.update": "Update fehlgeschlagen: {detail}",
};
