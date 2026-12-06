; Intégration Explorateur (menu contextuel classique) — HKCU uniquement, sans droits administrateur.
; Windows 11 : ces entrées apparaissent sous « Afficher plus d'options » (menu classique).
; Libellés sans accents (compatibilité maximale). Tout est retiré à la désinstallation.

!macro COMPACT_ADD_ARCHIVE_EXT EXT
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Open" "" "Ouvrir avec Compact"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Extract" "" "Extraire ici avec Compact"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Extract\command" "" '"$INSTDIR\compact-cli.exe" extract "%1" --pause'
!macroend

!macro COMPACT_DEL_ARCHIVE_EXT EXT
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Open"
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\Compact.Extract"
!macroend

; Sous-menu en cascade « Compresser avec Compact » : ZIP, 7z, TAR, ISO. La sortie est creee a cote de l'element.
!macro COMPACT_ADD_COMPRESS ROOT
  DeleteRegKey HKCU "Software\Classes\${ROOT}\shell\Compact.Compress"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress" "MUIVerb" "Compresser avec Compact"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress" "SubCommands" ""
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress" "Icon" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\1zip" "" "ZIP (.zip)"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\1zip\command" "" '"$INSTDIR\compact-cli.exe" create "%1.zip" "%1" --profile universal --pause'
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\2sevenz" "" "7-Zip (.7z)"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\2sevenz\command" "" '"$INSTDIR\compact-cli.exe" create "%1.7z" "%1" --format 7z --pause'
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\3tar" "" "TAR (.tar)"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\3tar\command" "" '"$INSTDIR\compact-cli.exe" create "%1.tar" "%1" --format tar --pause'
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\4iso" "" "Image disque (.iso)"
  WriteRegStr HKCU "Software\Classes\${ROOT}\shell\Compact.Compress\shell\4iso\command" "" '"$INSTDIR\compact-cli.exe" create "%1.iso" "%1" --format iso --pause'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".zip"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".7z"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".tar"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".gz"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".xz"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".tgz"
  !insertmacro COMPACT_ADD_ARCHIVE_EXT ".001"
  !insertmacro COMPACT_ADD_COMPRESS "*"
  !insertmacro COMPACT_ADD_COMPRESS "Directory"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".zip"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".7z"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".tar"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".gz"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".xz"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".tgz"
  !insertmacro COMPACT_DEL_ARCHIVE_EXT ".001"
  DeleteRegKey HKCU "Software\Classes\*\shell\Compact.Compress"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Compact.Compress"
!macroend
