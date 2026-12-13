<p align="center">
  <img src="branding/icon-256.png" width="128" alt="Domanage icon: a faceted emerald egg with a golden orbit">
</p>

<h1 align="center">Domanage</h1>

<p align="center">Multi-account organizer for <strong>Dofus 3</strong> on Windows and macOS.</p>

Domanage finds your open Dofus windows and lets you switch characters with a single key (**F1–F8**), from an always-on-top floating bar, or from the system tray.

> Domanage **only switches window focus**. It never sends keys or clicks to the game, never mirrors actions across windows, and never reads the client's memory or network traffic. It stays on the same side of Ankama's rules as the well-known "organizer" tools.

## Features

- **Automatic detection** of Dofus windows. The character name and class are read from the window title (`Name - Class - version - Release`).
- **Global, exclusive hotkeys**. They default to F1–F8, and any key or combination can be set. There are also next/previous account hotkeys. While the app is open, those keys work only for it. Optionally, they can be active only while a Dofus window has focus.
- **Pause hotkeys** from the app or the tray, to give the keys back to other programs.
- **No `fn` needed on Mac keyboards**: while the hotkeys are active, F1–F8 switch accounts without holding `fn`. Only the keys whose slot has an open account are taken; the rest keep their brightness, volume and media functions.
- **Three sort modes**:
  - **Manual**: drag the accounts in the list.
  - **Initiative**: sorted by the initiative you enter for each account.
  - **Fight**: the order is learned automatically from the turn sequence.
- **Turn indicator**: highlights the account whose turn it is when its window flashes at turn start.
- **Auto-focus on turn** (optional): brings that account's window to the front.
- **Floating bar**, always on top, with one button per account. It can be dragged, set horizontal or vertical, and its opacity adjusted.
- **System tray**: account list, pause hotkeys, show/hide the bar. Closing the window keeps the app running.
- **Six languages**, the ones available in Dofus: Français, English, Español, Português, Deutsch and Italiano. The app follows the system language by default.
- **Launch at startup** (optional, off by default). It opens minimized in the tray.
- **Installer or portable** version, and a single running instance.

### Turn detection

Turn on the turn-start notification in Dofus. When a character's turn starts, the game flashes its window in the taskbar, and Domanage uses that signal to:

- highlight the account whose turn it is;
- focus it, if auto-focus is on;
- in **Fight** mode, build the order of the round. When a character plays again in the next round, the list is reordered. The window that already has focus does not flash, so whoever had focus is taken as the previous turn.

Limitations:

- Windows only for now.
- If the game also flashes the window for other reasons, such as a private message, that counts as a turn.
- Windows sometimes refuses to let a background app bring a window to the front. Domanage never simulates key presses to get around that, so in that case the window only flashes in the taskbar.

## Download

Get the latest version from the **[Releases](../../releases)** page:

| File | What it is |
|---|---|
| `Domanage_<version>_x64-setup.exe` | **Installer**: Start menu shortcut and uninstaller, no admin rights needed. Settings live in `%APPDATA%`. |
| `Domanage_<version>_x64-portable.zip` | **Portable**: unzip anywhere (even a USB drive) and run `Domanage.exe`. Settings and cache stay in the `data` folder next to it. |

Both use **the same executable**. What turns portable mode on is the `portable.txt` file next to the `.exe`. The installed and portable versions don't run at the same time, because the app is single-instance.

The app is not code-signed. On first launch, Windows SmartScreen may warn you ("More info" → "Run anyway"). On macOS, Gatekeeper asks you to open it from the context menu (right-click → Open).

## Development

Built with [Tauri 2](https://tauri.app) (Rust) and a Svelte 5 + TypeScript interface.

### Requirements

- [Node.js](https://nodejs.org) 20+
- [Rust](https://rustup.rs) stable
- **Windows**: Visual Studio Build Tools with the "Desktop development with C++" workload, and WebView2 (included with Windows 11)
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)

> Don't keep the project inside a synced folder such as Google Drive or OneDrive: `npm install` fails there and builds produce several GB.

### Commands

```bash
npm install
npm run tauri dev      # run in development mode
npm run tauri build    # build the executable and installer
npm run package:win    # collect the release files (installer + portable zip) into release/
npm run check          # UI type check
cd src-tauri && cargo test
```

Each OS builds its own packages: Windows produces the `.exe` files, and macOS the `.dmg` and `.app` (in `src-tauri/target/release/bundle/`).

## Versions and releases

- **`main`** is always releasable. Changes go through branches (`feat/…`, `fix/…`) and pull requests. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **Versions** follow [SemVer](https://semver.org/): fix `0.4.1`, feature `0.5.0`, breaking `1.0.0`. Each version has a `v0.4.0` tag.
- **[CHANGELOG.md](CHANGELOG.md)**: every user-facing change goes under **`## [Unreleased]`** as it's made. That text becomes the release notes.

To release, from `main`:

```bash
npm run release 0.4.0 -- --push
```

The command:

1. checks there are no pending changes and that "Unreleased" has content;
2. bumps the version in `package.json`, `tauri.conf.json` and `Cargo.toml`;
3. turns "Unreleased" into `## [0.4.0] - date` and adds a new empty section;
4. commits "Release 0.4.0", creates the `v0.4.0` tag and pushes everything (`--push`).

When the tag reaches GitHub, the [release workflow](.github/workflows/release.yml) builds on Windows and publishes a **Release** with the installer and the portable zip. It takes about 10 minutes. To rebuild the files for an existing tag, run the workflow manually: Actions → Release → *Run workflow*.

## Visual identity

The icon is an original design (a faceted emerald egg with a golden orbit). It is not based on any in-game art.

Icons, logo and installer images are generated from code in `scripts/brand.mjs`. After changing the design, regenerate everything with:

```bash
npm run brand
```

It produces:

- `branding/icon.svg`: the detailed icon, used from 48 px up.
- `branding/icon-small.svg`: the simplified icon, for 16–32 px (taskbar and tray).
- The app icons: an `.ico` with each size in the right version, plus `.icns`, PNGs and the tray icon.
- The NSIS installer images (`src-tauri/installer/*.bmp`) and the in-app logo (`src/assets/logo.svg`).

## Project structure

```
.github/workflows/        Release automation (every v* tag)
branding/                 Icon sources (SVG) and previews
scripts/brand.mjs         Generates icons, logo and installer images
scripts/release.mjs       Prepares a release (version, changelog, commit, tag)
scripts/package-windows.ps1  Builds release/ (installer + portable zip)
src/                      UI (Svelte)
  App.svelte              Main window: list, sorting, status
  lib/Overlay.svelte      Floating bar
  lib/Settings.svelte     Settings
  lib/LanguagePicker.svelte, lib/Flag.svelte  Language choice with flags
  lib/i18n.svelte.ts      Translation runtime
  locales/                Translations (en is the source)
src-tauri/src/            Backend (Rust)
  platform/win.rs         Windows: list/focus windows, turn detection
  platform/mac.rs         macOS: list/focus windows (Accessibility)
  watcher.rs              Loop tracking windows, focus, hotkeys and the bar
  hotkeys.rs              Global hotkey registration
  turns.rs                Turn tracking and fight order learning
  state.rs, config.rs     App state, sorting and saved settings
  overlay.rs, tray.rs     Floating bar and tray (tray texts in i18n.rs)
  portable.rs, autostart.rs  Portable mode and launch at startup
```

Settings location:

- **Portable**: `data\config.json`, next to the executable
- **Windows**: `%APPDATA%\app.domanage\config.json`
- **macOS**: `~/Library/Application Support/app.domanage/config.json`

## Status

| Platform | Status |
|---|---|
| Windows | Working |
| macOS | Window detection, hotkeys, floating bar and tray. Needs the Accessibility permission (System Settings → Privacy & Security → Accessibility). Turn detection is not available yet. |

Domanage is not affiliated with or endorsed by Ankama. Dofus is a registered trademark of Ankama.
