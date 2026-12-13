#!/usr/bin/env bash
# Collects the macOS release files into release/:
#   Domanage_<version>_universal.dmg             (download)
#   Domanage_<version>_universal.app.tar.gz(.sig) (automatic updates)
# Run after `npm run tauri build -- --target universal-apple-darwin`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(node -p "require('$root/src-tauri/tauri.conf.json').version")"
name="Domanage_${version}_universal"
bundle="$root/src-tauri/target/universal-apple-darwin/release/bundle"
out="$root/release"

dmg="$bundle/dmg/${name}.dmg"
app_tar="$bundle/macos/Domanage.app.tar.gz"
for f in "$dmg" "$app_tar" "$app_tar.sig"; do
  [ -f "$f" ] || { echo "Missing $f. Run: npm run tauri build -- --target universal-apple-darwin" >&2; exit 1; }
done

mkdir -p "$out"
cp "$dmg" "$out/${name}.dmg"
cp "$app_tar" "$out/${name}.app.tar.gz"
cp "$app_tar.sig" "$out/${name}.app.tar.gz.sig"
ls -lh "$out"
