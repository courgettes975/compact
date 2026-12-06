<#
.SYNOPSIS
  Integration Explorateur (menu contextuel classique) pour la version portable. HKCU seulement, sans droits admin.
.EXAMPLE
  .\shell-integration.ps1 -Install      # ajoute les entrees (RLE Archive.exe et rle.exe dans le meme dossier)
  .\shell-integration.ps1 -Uninstall    # retire toutes les entrees ajoutees
#>
param([switch]$Install, [switch]$Uninstall, [string]$Dir = $PSScriptRoot)
$ErrorActionPreference = 'Stop'
if ($Install -eq $Uninstall) { throw 'Utiliser -Install OU -Uninstall' }
$exts = @('.zip', '.7z', '.tar', '.gz', '.xz', '.tgz', '.001')
$base = 'Software\Classes'
$gui = Join-Path $Dir 'rle-archive-app.exe'
$cli = Join-Path $Dir 'rle.exe'
# API .NET (HKCU) : la cle "*" serait sinon interpretee comme un joker par les cmdlets de provider.
$hkcu = [Microsoft.Win32.Registry]::CurrentUser
function Set-Verb($root, $name, $label, $cmd) {
  $k = $hkcu.CreateSubKey("$root\shell\$name"); $k.SetValue('', $label); $k.Close()
  $c = $hkcu.CreateSubKey("$root\shell\$name\command"); $c.SetValue('', $cmd); $c.Close()
}
function Remove-Verb($root, $name) { $hkcu.DeleteSubKeyTree("$root\shell\$name", $false) }
if ($Install) {
  foreach ($p in @($gui, $cli)) { if (-not (Test-Path $p)) { throw "Introuvable : $p" } }
  foreach ($e in $exts) {
    $r = "$base\SystemFileAssociations\$e"
    Set-Verb $r 'RLEArchive.Open' 'Ouvrir avec RLE Archive' ('"{0}" "%1"' -f $gui)
    Set-Verb $r 'RLEArchive.Extract' 'Extraire ici avec RLE Archive' ('"{0}" extract "%1" --pause' -f $cli)
  }
  $c = '"{0}" create "%1.zip" "%1" --profile universal --pause' -f $cli
  Set-Verb "$base\*" 'RLEArchive.Compress' 'Compresser avec RLE Archive (zip)' $c
  Set-Verb "$base\Directory" 'RLEArchive.Compress' 'Compresser avec RLE Archive (zip)' $c
  'Entrees ajoutees (HKCU).'
} else {
  foreach ($e in $exts) { $r = "$base\SystemFileAssociations\$e"; Remove-Verb $r 'RLEArchive.Open'; Remove-Verb $r 'RLEArchive.Extract' }
  Remove-Verb "$base\*" 'RLEArchive.Compress'
  Remove-Verb "$base\Directory" 'RLEArchive.Compress'
  'Entrees retirees (HKCU).'
}
