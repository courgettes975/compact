<#
.SYNOPSIS
  Test Windows reproductible : installation silencieuse (utilisateur courant, dossier temporaire),
  verification des fichiers + entrees Explorateur (HKCU) + execution des verbes, puis desinstallation
  et verification qu'il ne reste rien. Sort avec code 1 au premier ecart.
  Prerequis : `npx tauri build` fait (installateur NSIS). Modifie seulement HKCU et un dossier temporaire.
#>
param([string]$Setup = (Get-ChildItem (Join-Path $PSScriptRoot '..\..\frontend\src-tauri\target\release\bundle\nsis\*-setup.exe') | Select-Object -First 1).FullName)
$ErrorActionPreference = 'Stop'
$fail = 0
function Check($name, $ok) { if ($ok) { "PASS  $name" } else { "FAIL  $name"; $script:fail++ } }
# chemins avec espaces + accents : cas reel d'un profil utilisateur francais
$inst = Join-Path $env:TEMP 'rle inst tést'; $w = Join-Path $env:TEMP 'rle shell tést'
Remove-Item $inst, $w -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory "$w\proj" -Force | Out-Null; 'hello' | Set-Content "$w\proj\a.txt"
$verb = 'HKCU:\Software\Classes\SystemFileAssociations\.zip\shell\RLEArchive.Open'
Check 'avant : aucune entree' (-not (Test-Path $verb))

$p = Start-Process $Setup -ArgumentList '/S', "/D=$inst" -Wait -PassThru
Check 'installation (code 0)' ($p.ExitCode -eq 0)
# mise a jour : reinstaller par-dessus (meme dossier) doit reussir, garder une seule entree, ne pas toucher un fichier utilisateur
'keep' | Set-Content "$inst\user-note.txt"
$p = Start-Process $Setup -ArgumentList '/S', "/D=$inst" -Wait -PassThru
Check 'mise a jour par-dessus (code 0)' ($p.ExitCode -eq 0)
Check 'mise a jour : une seule entree de desinstallation' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'RLE*').Count -eq 1)
Check 'mise a jour : fichier utilisateur conserve' ((Get-Content "$inst\user-note.txt" -ErrorAction SilentlyContinue) -eq 'keep')
Remove-Item "$inst\user-note.txt" -Force -ErrorAction SilentlyContinue
foreach ($f in 'rle-archive-app.exe', 'rle.exe', 'uninstall.exe') { Check "fichier $f" (Test-Path "$inst\$f") }
Check 'rle.exe --version' ((& "$inst\rle.exe" --version) -like 'rle *')
Check 'entree Ouvrir (.zip)' ((Get-ItemProperty "$verb\command").'(default)' -like "*rle-archive-app.exe* `"%1`"")
Check 'entree Compresser (*)' (Test-Path -LiteralPath 'HKCU:\Software\Classes\*\shell\RLEArchive.Compress\command')
Check 'entree Compresser (dossier)' (Test-Path -LiteralPath 'HKCU:\Software\Classes\Directory\shell\RLEArchive.Compress\command')
Check 'entree de desinstallation' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'RLE*').Count -eq 1)

# execution des verbes enregistres comme le ferait l'Explorateur (stdin ferme)
$cmp = (Get-ItemProperty -LiteralPath 'HKCU:\Software\Classes\Directory\shell\RLEArchive.Compress\command').'(default)'.Replace('%1', "$w\proj")
cmd /c "$cmp < NUL" | Out-Null
Check 'verbe Compresser -> proj.zip' (Test-Path "$w\proj.zip")
$ext = (Get-ItemProperty "HKCU:\Software\Classes\SystemFileAssociations\.zip\shell\RLEArchive.Extract\command").'(default)'.Replace('%1', "$w\proj.zip")
cmd /c "$ext < NUL" | Out-Null
Check 'verbe Extraire -> proj\proj\a.txt' ((Get-Content "$w\proj\proj\a.txt" -ErrorAction SilentlyContinue) -eq 'hello')

$g = Start-Process "$inst\rle-archive-app.exe" -ArgumentList "`"$w\proj.zip`"" -PassThru; Start-Sleep 6
Check 'GUI demarre avec un fichier en argument' (-not $g.HasExited)
Stop-Process -Id $g.Id -Force
Get-Process rle -ErrorAction SilentlyContinue | Stop-Process -Force

$p = Start-Process "$inst\uninstall.exe" -ArgumentList '/S' -Wait -PassThru; Start-Sleep 3
Check 'desinstallation (code 0)' ($p.ExitCode -eq 0)
Check 'dossier supprime' (-not (Test-Path $inst))
Check 'entree .zip retiree' (-not (Test-Path $verb))
Check 'entree * retiree' (-not (Test-Path -LiteralPath 'HKCU:\Software\Classes\*\shell\RLEArchive.Compress'))
Check 'entree dossier retiree' (-not (Test-Path -LiteralPath 'HKCU:\Software\Classes\Directory\shell\RLEArchive.Compress'))
Check 'entree de desinstallation retiree' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'RLE*').Count -eq 0)
Remove-Item $w -Recurse -Force -ErrorAction SilentlyContinue
"$fail echec(s)"; exit ([int]($fail -gt 0))
