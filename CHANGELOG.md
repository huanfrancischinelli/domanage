# Changelog

All notable changes to this project. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.0] - 2026-12-13

### Added
- macOS support: Dofus windows are detected with their character names, and hotkeys, the floating bar and the tray switch between them. macOS asks for the Accessibility permission on first launch; until it is granted, the app shows a banner with a button that opens the right System Settings page. Turn detection is still Windows only.
- macOS: the F keys work without holding `fn`. While the hotkeys are active, an F key whose slot has an open account switches to it instead of changing brightness, volume, Mission Control and so on; the other keys keep their usual function.

- macOS release: a universal `.dmg` (Apple Silicon and Intel) is published with every version, next to the Windows files.
- Automatic updates: the app checks for new versions on startup and twice a day, and installs them with one click ("Update and restart"). Portable copies show the new version with a download button. The check can be turned off in the settings, or run by hand.
- Log file (`domanage.log`) recording the game windows found, hotkey problems and errors, with an "Open logs folder" button in the settings.
- The settings file now has a format version, so future versions can migrate it safely. A file saved by a newer version is kept as a copy before being read.

### Fixed
- macOS: minimized Dofus windows are restored and brought to the front.

## [0.4.1] - 2026-12-06

### Security
- The app no longer sends any synthetic keystroke: the "Alt tap" fallback used to force a window to the front was removed. Switching relies only on window focus APIs.
- Strict Content Security Policy for the interface, and the windows only get the permissions they use (events and their own window).
- Release workflow: third-party actions pinned to exact commits; checkout without stored credentials.

### Fixed
- Settings are written atomically, so a crash or power loss can no longer leave a half-written file. An unreadable settings file is kept as `config.json.bad` instead of being overwritten.
- The floating bar comes back to the top of the screen if it was saved on a monitor that is no longer connected.
- An unexpected error in the background loop no longer stops hotkeys and the floating bar for the rest of the session.
- Out-of-range values in the settings file (overlay opacity, initiative) are ignored.

### Added
- Continuous integration: tests and type checks run on every pull request.

## [0.4.0] - 2026-12-06

### Added
- The app is now **Domanage**, with a new icon: an original faceted emerald egg with a golden "switch" orbit.
- Interface in six languages, the ones available in Dofus: Français, English, Español, Português, Deutsch and Italiano. It follows the system language by default and can be changed in the settings (with flags of each language's main countries). The tray menu and the installer are translated too.
- Settings from previous versions are migrated automatically.

### Changed
- Repository, code, docs and release process standardized in English.
- Portable mode now stores its settings in a `data` folder (was `dados`).
- Release files are now named `Domanage_<version>_x64-setup.exe` and `Domanage_<version>_x64-portable.zip`.

## [0.3.0] - 2026-12-06

### Added
- Portable version: with a `portable.txt` next to the executable, settings and cache are stored in a folder next to it.
- The settings show where the configuration is saved.
- Automatic GitHub releases: installer and portable `.zip` for every `v*` tag.

## [0.2.0] - 2026-12-06

### Added
- Visual identity: custom icon (detailed and simplified versions) and in-app logo.
- Executable with name, version and author; Portuguese installer with themed images.
- Turn indicator and always-on-top floating bar.
- Option to launch at startup (off by default).
- Hotkeys exclusive to the app, with pause and conflict warning.
- Single instance.

## [0.1.0] - 2026-12-06

### Added
- Detection of Dofus 3 windows and F1–F8 hotkeys to switch accounts.
- Manual sorting, by initiative, or learned from the turn order in fights.
- Automatic focus on turn start (Windows) and system tray.
