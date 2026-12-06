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
$inst = Join-Path $env:TEMP 'compact-cli inst tést'; $w = Join-Path $env:TEMP 'compact-cli shell tést'
Remove-Item $inst, $w -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory "$w\proj" -Force | Out-Null; 'hello' | Set-Content "$w\proj\a.txt"
$verb = 'HKCU:\Software\Classes\SystemFileAssociations\.zip\shell\Compact.Open'
Check 'avant : aucune entree' (-not (Test-Path $verb))

$p = Start-Process $Setup -ArgumentList '/S', "/D=$inst" -Wait -PassThru
Check 'installation (code 0)' ($p.ExitCode -eq 0)
# mise a jour : reinstaller par-dessus (meme dossier) doit reussir, garder une seule entree, ne pas toucher un fichier utilisateur
'keep' | Set-Content "$inst\user-note.txt"
$p = Start-Process $Setup -ArgumentList '/S', "/D=$inst" -Wait -PassThru
Check 'mise a jour par-dessus (code 0)' ($p.ExitCode -eq 0)
Check 'mise a jour : une seule entree de desinstallation' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'Compact*').Count -eq 1)
Check 'mise a jour : fichier utilisateur conserve' ((Get-Content "$inst\user-note.txt" -ErrorAction SilentlyContinue) -eq 'keep')
Remove-Item "$inst\user-note.txt" -Force -ErrorAction SilentlyContinue
foreach ($f in 'compact-app.exe', 'compact-cli.exe', 'uninstall.exe') { Check "fichier $f" (Test-Path "$inst\$f") }
Check 'compact-cli.exe --version' ((& "$inst\compact-cli.exe" --version) -like 'compact-cli *')
Check 'entree Ouvrir (.zip)' ((Get-ItemProperty "$verb\command").'(default)' -like "*compact-app.exe* `"%1`"")
foreach ($root in '*', 'Directory') {
  $m = "HKCU:\Software\Classes\$root\shell\Compact.Compress"
  Check "menu Compresser ($root) en cascade" (((Get-ItemProperty -LiteralPath $m).SubCommands -eq '') -and ((Get-ItemProperty -LiteralPath $m).MUIVerb -eq 'Compresser avec Compact'))
  foreach ($v in '1zip', '2sevenz', '3tar', '4iso') { Check "sous-menu $root\$v" (Test-Path -LiteralPath "$m\shell\$v\command") }
}
Check 'entree de desinstallation' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'Compact*').Count -eq 1)

# execution des verbes enregistres comme le ferait l'Explorateur (stdin ferme)
# chaque format du sous-menu sur un dossier, comme l'Explorateur (stdin ferme)
foreach ($t in @(@('1zip','.zip'), @('2sevenz','.7z'), @('3tar','.tar'), @('4iso','.iso'))) {
  $cmp = (Get-ItemProperty -LiteralPath "HKCU:\Software\Classes\Directory\shell\Compact.Compress\shell\$($t[0])\command").'(default)'.Replace('%1', "$w\proj")
  cmd /c "$cmp < NUL" | Out-Null
  Check "verbe Compresser -> proj$($t[1])" ((Test-Path "$w\proj$($t[1])") -and ((Get-Item "$w\proj$($t[1])").Length -gt 0))
}
# l'ISO produit se monte dans Windows et contient le fichier
$im = Mount-DiskImage -ImagePath "$w\proj.iso" -PassThru
$dl = ($im | Get-Volume).DriveLetter
Check 'ISO montable, contenu lisible' ((Get-Content "${dl}:\proj\a.txt" -ErrorAction SilentlyContinue) -eq 'hello')
Dismount-DiskImage -ImagePath "$w\proj.iso" | Out-Null
$ext = (Get-ItemProperty "HKCU:\Software\Classes\SystemFileAssociations\.zip\shell\Compact.Extract\command").'(default)'.Replace('%1', "$w\proj.zip")
cmd /c "$ext < NUL" | Out-Null
Check 'verbe Extraire -> proj\proj\a.txt' ((Get-Content "$w\proj\proj\a.txt" -ErrorAction SilentlyContinue) -eq 'hello')

$g = Start-Process "$inst\compact-app.exe" -ArgumentList "`"$w\proj.zip`"" -PassThru; Start-Sleep 6
Check 'GUI demarre avec un fichier en argument' (-not $g.HasExited)
Stop-Process -Id $g.Id -Force
Get-Process compact-cli -ErrorAction SilentlyContinue | Stop-Process -Force

$p = Start-Process "$inst\uninstall.exe" -ArgumentList '/S' -Wait -PassThru; for ($i = 0; $i -lt 60 -and (Test-Path $inst); $i++) { Start-Sleep 1 }  # le desinstallateur NSIS se relance en arriere-plan
Check 'desinstallation (code 0)' ($p.ExitCode -eq 0)
Check 'dossier supprime' (-not (Test-Path $inst))
Check 'entree .zip retiree' (-not (Test-Path $verb))
Check 'entree * retiree' (-not (Test-Path -LiteralPath 'HKCU:\Software\Classes\*\shell\Compact.Compress'))
Check 'entree dossier retiree' (-not (Test-Path -LiteralPath 'HKCU:\Software\Classes\Directory\shell\Compact.Compress'))
Check 'entree de desinstallation retiree' (@(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object DisplayName -like 'Compact*').Count -eq 0)
Remove-Item $w -Recurse -Force -ErrorAction SilentlyContinue
# L'installateur memorise le dossier d'installation (HKCU\Software\compact) : on l'efface pour ne pas piéger une vraie installation ulterieure dans le dossier de test.
Remove-Item 'HKCU:\Software\compact' -Recurse -Force -ErrorAction SilentlyContinue
"$fail echec(s)"; exit ([int]($fail -gt 0))