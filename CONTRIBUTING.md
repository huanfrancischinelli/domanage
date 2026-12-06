# Contributing

This is a small project with a simple, consistent workflow. Everything (code, comments, commits, issues, docs) is written in **English**; the app itself is translated in `src/locales/`.

## Branches and pull requests

- `main` is always releasable.
- Work on a branch named after the change: `feat/…`, `fix/…`, `docs/…`, `chore/…`.
- Open a pull request into `main`; describe what changed and how it was tested.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add Italian translation
fix(hotkeys): retry when a key is already taken
docs: explain portable mode
```

Common types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`.

## Changelog

Every user-facing change gets a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md), in the same pull request. That text becomes the release notes.

## Translations

- `src/locales/en.ts` is the source; every other locale must have the same keys (TypeScript checks this).
- Use the terms the Dofus community uses in each language (e.g. *Initiative*/*Iniciativa*, *tour*/*turno*/*Zug*).
- The few texts drawn by the backend (tray menu) live in `src-tauri/src/i18n.rs`.

## Checks before a pull request

```bash
npm run check                 # UI type check
cd src-tauri && cargo test    # backend tests
```

## Releases

See [README → Versions and releases](README.md#versions-and-releases).
