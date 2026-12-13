// Source language: every other locale must provide the same keys (checked by TypeScript).
export const en = {
  "app.title": "Accounts",
  "app.settings": "Settings",
  "app.loading": "Loading…",
  "app.trayHint": "Closing this window keeps the app in the tray.",

  "sort.label": "Sort order",
  "sort.manual": "Manual",
  "sort.initiative": "Initiative",
  "sort.combat": "Fight",
  "sort.hint.manual": "Drag the accounts to set their order.",
  "sort.hint.initiative": "Sorted by the initiative you entered, highest first.",
  "sort.hint.combat": "The order is learned automatically from the turn order in fights. You can still drag.",
  "sort.hint.combatUnavailable": "Learning from fights is not available on this system yet.",

  "permission.title": "Allow Domanage in Accessibility",
  "permission.body":
    "macOS needs this permission so Domanage can read the character names and switch between Dofus windows. Turn on Domanage in System Settings → Privacy & Security → Accessibility.",
  "permission.open": "Open System Settings",

  "empty.title": "No Dofus window found.",
  "empty.body":
    "Open the game clients; they show up here automatically. If they don't, check the process name in the settings (current: {names}).",

  "account.connecting": "Connecting…",
  "account.focus": "Switch to this account",
  "account.turnBadge": "turn",
  "account.initiative": "Initiative",
  "account.initiativeOf": "Initiative of {name}",

  "hotkeys.conflict":
    "Could not reserve {keys}: another program already uses that key. Close that program or pick another hotkey in the settings.",
  "hotkeys.paused": "Hotkeys paused: the keys work normally in other programs.",
  "hotkeys.activeExclusive": "Hotkeys active and exclusive to Domanage.",
  "hotkeys.activeFocused": "Hotkeys active while a Dofus window has focus.",
  "hotkeys.pause": "Pause",
  "hotkeys.resume": "Resume",

  "overlay.show": "Show floating bar",
  "overlay.hide": "Hide floating bar",
  "overlay.drag": "Drag to move",
  "overlay.turnOf": "{name}'s turn",

  "settings.language": "Language",
  "settings.languageAuto": "System",
  "settings.slotHotkeys": "Account hotkeys",
  "settings.account": "Account {n}",
  "settings.navigation": "Navigation",
  "settings.next": "Next account",
  "settings.prev": "Previous account",
  "settings.scope": "When hotkeys work",
  "settings.scopeAlways": "Always, exclusive to Domanage",
  "settings.recommended": "(recommended)",
  "settings.scopeAlwaysHint":
    "While the app is open, these keys reach no other program. Use “Pause” to free them temporarily.",
  "settings.scopeFocused": "Only while a Dofus window has focus",
  "settings.turns": "Turns",
  "settings.autoFocus": "Switch to an account automatically when its turn starts",
  "settings.turnHint": "Turn on the turn-start notification in Dofus: the app detects when the window flashes.",
  "settings.turnUnavailable": "Turn detection is not available on this system yet.",
  "settings.overlay": "Floating bar",
  "settings.overlayShow": "Show the always-on-top bar while accounts are open",
  "settings.overlayVertical": "Vertical bar",
  "settings.overlayOpacity": "Opacity: {value}%",
  "settings.overlayReset": "Move the bar back to the top of the screen",
  "settings.system": "System",
  "settings.launchAtLogin": "Launch at startup (opens minimized in the tray)",
  "settings.advanced": "Advanced",
  "settings.processNames": "Game process names (comma separated)",
  "settings.portable": "Portable mode.",
  "settings.configPath": "Settings saved in",
  "settings.cancel": "Cancel",
  "settings.save": "Save",

  "hotkey.press": "press a key…",
  "hotkey.help": "Click, then press the key. Backspace clears, Esc cancels.",
  "hotkey.label": "Hotkey: {name}",

  "error.invalidHotkey": "Invalid hotkey: {hotkey}",
  "error.duplicateHotkey": "Hotkey used twice: {first} and {second}",
  "error.noProcessNames": "Enter at least one process name.",
  "error.autostart": "Could not change launch at startup: {detail}",
  "error.unknown": "Something went wrong: {detail}",

  "update.available": "Version {version} is available.",
  "update.install": "Update and restart",
  "update.installing": "Updating…",
  "update.download": "Download",
  "settings.updates": "Updates",
  "settings.checkUpdates": "Check for updates automatically",
  "settings.checkNow": "Check now",
  "settings.checking": "Checking…",
  "settings.upToDate": "You have the latest version ({version}).",
  "settings.version": "Version {version}",
  "settings.openLogs": "Open logs folder",
  "error.update": "Could not update: {detail}",
} as const;

export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;
