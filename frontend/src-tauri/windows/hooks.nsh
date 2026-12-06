; Intégration Explorateur (menu contextuel classique) — HKCU uniquement, sans droits administrateur.
; Windows 11 : ces entrées apparaissent sous « Afficher plus d'options » (menu classique).
; Libellés sans accents (compatibilité maximale). Tout est retiré à la désinstallation.

!macro RLE_ADD_ARCHIVE_EXT EXT
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Open" "" "Ouvrir avec RLE Archive"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Extract" "" "Extraire ici avec RLE Archive"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Extract\command" "" '"$INSTDIR\rle.exe" extract "%1" --pause'
!macroend

!macro RLE_DEL_ARCHIVE_EXT EXT
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Open"
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\${EXT}\shell\RLEArchive.Extract"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro RLE_ADD_ARCHIVE_EXT ".zip"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".7z"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".tar"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".gz"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".xz"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".tgz"
  !insertmacro RLE_ADD_ARCHIVE_EXT ".001"
  WriteRegStr HKCU "Software\Classes\*\shell\RLEArchive.Compress" "" "Compresser avec RLE Archive (zip)"
  WriteRegStr HKCU "Software\Classes\*\shell\RLEArchive.Compress\command" "" '"$INSTDIR\rle.exe" create "%1.zip" "%1" --profile universal --pause'
  WriteRegStr HKCU "Software\Classes\Directory\shell\RLEArchive.Compress" "" "Compresser avec RLE Archive (zip)"
  WriteRegStr HKCU "Software\Classes\Directory\shell\RLEArchive.Compress\command" "" '"$INSTDIR\rle.exe" create "%1.zip" "%1" --profile universal --pause'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro RLE_DEL_ARCHIVE_EXT ".zip"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".7z"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".tar"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".gz"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".xz"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".tgz"
  !insertmacro RLE_DEL_ARCHIVE_EXT ".001"
  DeleteRegKey HKCU "Software\Classes\*\shell\RLEArchive.Compress"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\RLEArchive.Compress"
!macroend
