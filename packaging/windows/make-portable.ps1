<#
.SYNOPSIS
  Construit la version portable : dossier + zip (exe GUI, compact-cli.exe, scripts, LISEZMOI) et son SHA-256.
  Prerequis : build release deja fait (cargo build --release dans backend ; tauri build --no-bundle dans frontend).
#>
param([string]$Version = '0.9.0', [string]$Out = (Join-Path $PSScriptRoot '..\..\dist'))
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$gui = Join-Path $root 'frontend\src-tauri\target\release\compact-app.exe'
$cli = Join-Path $root 'backend\target\release\compact-cli.exe'
foreach ($p in @($gui, $cli)) { if (-not (Test-Path $p)) { throw "Introuvable : $p (faire d'abord les builds release)" } }
$name = "Compact-$Version-windows-x64-portable"
$stage = Join-Path $Out $name
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage -Force | Out-Null
Copy-Item $gui, $cli, (Join-Path $PSScriptRoot 'shell-integration.ps1') $stage
@"
Compact $Version - version portable (Windows x64)

- Lancer compact-app.exe (interface) ou compact-cli.exe (ligne de commande : compact-cli --help).
- Necessite Microsoft Edge WebView2 Runtime (present par defaut sur Windows 11).
- Aucune installation, rien n'est ecrit hors de ce dossier, sauf si vous lancez :
    powershell -ExecutionPolicy Bypass -File shell-integration.ps1 -Install     (menu contextuel, HKCU)
    powershell -ExecutionPolicy Bypass -File shell-integration.ps1 -Uninstall   (retire tout)
- Desinstaller = supprimer ce dossier (apres -Uninstall si le menu a ete installe).
- Binaire NON signe : Windows SmartScreen peut afficher un avertissement.
"@ | Set-Content (Join-Path $stage 'LISEZMOI.txt') -Encoding utf8
$zip = Join-Path $Out "$name.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path "$stage\*" -DestinationPath $zip
$h = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
"$h  $name.zip" | Set-Content "$zip.sha256" -Encoding ascii
"$zip`n$h"
