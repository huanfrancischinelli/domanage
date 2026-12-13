# Collects the Windows release files into release/:
#   Domanage_<version>_x64-setup.exe     (installer)
#   Domanage_<version>_x64-portable.zip  (portable)
#   Domanage_<version>_x64-setup.exe.sig (automatic updates)
# Run after `npm run tauri build`.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$name = "Domanage_${version}_x64"
$target = "$root\src-tauri\target\release"
$out = "$root\release"

$exe = "$target\Domanage.exe"
$setup = Get-ChildItem "$target\bundle\nsis\Domanage_${version}_x64-setup.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not (Test-Path $exe) -or -not $setup) { throw "Build for version $version not found. Run: npm run tauri build" }

if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory $out | Out-Null
Copy-Item $setup.FullName "$out\$name-setup.exe"
# Signature for automatic updates (created by the build when the signing key is set).
$sig = "$($setup.FullName).sig"
if (Test-Path $sig) { Copy-Item $sig "$out\$name-setup.exe.sig" } else { Write-Warning "No updater signature: set TAURI_SIGNING_PRIVATE_KEY" }

# Portable: the same .exe + portable.txt (that file turns portable mode on).
$stage = "$out\stage\Domanage"
New-Item -ItemType Directory $stage -Force | Out-Null
Copy-Item $exe $stage
@"
Domanage $version (portable)

This file turns on portable mode: settings are kept in the "data" folder
next to the executable, and nothing is written to your user profile.
Delete this file to use the installed version's settings instead.

Requires WebView2 (included with Windows 11).
"@ | Set-Content "$stage\portable.txt" -Encoding utf8
Compress-Archive -Path $stage -DestinationPath "$out\$name-portable.zip"
Remove-Item "$out\stage" -Recurse -Force

Get-ChildItem $out | ForEach-Object { "{0}  ({1:N1} MB)" -f $_.Name, ($_.Length / 1MB) }
