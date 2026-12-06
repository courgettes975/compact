<#
.SYNOPSIS
  Integration Explorateur (menu contextuel classique) pour la version portable. HKCU seulement, sans droits admin.
.EXAMPLE
  .\shell-integration.ps1 -Install      # ajoute les entrees (Compact.exe et compact-cli.exe dans le meme dossier)
  .\shell-integration.ps1 -Uninstall    # retire toutes les entrees ajoutees
#>
param([switch]$Install, [switch]$Uninstall, [string]$Dir = $PSScriptRoot)
$ErrorActionPreference = 'Stop'
if ($Install -eq $Uninstall) { throw 'Utiliser -Install OU -Uninstall' }
$exts = @('.zip', '.7z', '.tar', '.gz', '.xz', '.tgz', '.001')
$base = 'Software\Classes'
$gui = Join-Path $Dir 'compact-app.exe'
$cli = Join-Path $Dir 'compact-cli.exe'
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
    Set-Verb $r 'Compact.Open' 'Ouvrir avec Compact' ('"{0}" "%1"' -f $gui)
    Set-Verb $r 'Compact.Extract' 'Extraire ici avec Compact' ('"{0}" extract "%1" --pause' -f $cli)
  }
  # Sous-menu en cascade : ZIP, 7z, TAR, ISO (sortie a cote de l'element).
  $subs = @(
    @('1zip',    'ZIP (.zip)',          '.zip', '--profile universal'),
    @('2sevenz', '7-Zip (.7z)',         '.7z',  '--format 7z'),
    @('3tar',    'TAR (.tar)',          '.tar', '--format tar'),
    @('4iso',    'Image disque (.iso)', '.iso', '--format iso'))
  foreach ($root in @("$base\*", "$base\Directory")) {
    $hkcu.DeleteSubKeyTree("$root\shell\Compact.Compress", $false)
    $k = $hkcu.CreateSubKey("$root\shell\Compact.Compress")
    $k.SetValue('MUIVerb', 'Compresser avec Compact'); $k.SetValue('SubCommands', ''); $k.SetValue('Icon', ('"{0}"' -f $gui)); $k.Close()
    foreach ($s in $subs) {
      Set-Verb "$root\shell\Compact.Compress" $s[0] $s[1] ('"{0}" create "%1{1}" "%1" {2} --pause' -f $cli, $s[2], $s[3])
    }
  }
  'Entrees ajoutees (HKCU).'
} else {
  foreach ($e in $exts) { $r = "$base\SystemFileAssociations\$e"; Remove-Verb $r 'Compact.Open'; Remove-Verb $r 'Compact.Extract' }
  Remove-Verb "$base\*" 'Compact.Compress'
  Remove-Verb "$base\Directory" 'Compact.Compress'
  'Entrees retirees (HKCU).'
}
