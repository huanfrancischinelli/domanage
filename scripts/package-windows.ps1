# Junta os arquivos de uma versão do Windows em release/:
#   Organizador-de-Contas_<versão>_x64-setup.exe     (instalador)
#   Organizador-de-Contas_<versão>_x64-portable.zip  (portátil)
# Rode depois de `npm run tauri build`.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Get-Content "$root\src-tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$name = "Organizador-de-Contas_${version}_x64"
$target = "$root\src-tauri\target\release"
$out = "$root\release"

$exe = "$target\Organizador de Contas.exe"
$setup = Get-ChildItem "$target\bundle\nsis\*_${version}_x64-setup.exe" | Select-Object -First 1
if (-not (Test-Path $exe) -or -not $setup) { throw "Build da versão $version não encontrado. Rode: npm run tauri build" }

if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory $out | Out-Null
Copy-Item $setup.FullName "$out\$name-setup.exe"

# Portátil: o mesmo .exe + portable.txt (é esse arquivo que ativa o modo portátil).
$stage = "$out\stage\Organizador de Contas"
New-Item -ItemType Directory $stage -Force | Out-Null
Copy-Item $exe $stage
@"
Organizador de Contas $version, versão portátil

Este arquivo ativa o modo portátil: a configuração fica na pasta "dados",
ao lado do executável, e nada é gravado na pasta do usuário.
Apague este arquivo para usar a configuração da versão instalada.

Requisito: WebView2 (já vem no Windows 11).
"@ | Set-Content "$stage\portable.txt" -Encoding utf8
Compress-Archive -Path $stage -DestinationPath "$out\$name-portable.zip"
Remove-Item "$out\stage" -Recurse -Force

Get-ChildItem $out | ForEach-Object { "{0}  ({1:N1} MB)" -f $_.Name, ($_.Length / 1MB) }
