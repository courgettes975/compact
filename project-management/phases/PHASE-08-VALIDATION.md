# PHASE-08 — Validation (2026-12-06)

Statut : EN VALIDATION — Windows x64 uniquement ; limites ci-dessous.

## Réalisé et mesuré
- **Installateur NSIS** (Tauri, mode *utilisateur courant* : aucun droit administrateur) : `RLE Archive_0.0.1_x64-setup.exe` — 3221114 octets, SHA-256 `f252fea10c317fa5748c1662350b4822991487e3c46367a5c7d2b3a0713b7927`. Installe `rle-archive-app.exe` (GUI), `rle.exe` (CLI), `uninstall.exe` et une entrée « Applications installées ».
- **Intégration Explorateur** (menu contextuel *classique*, HKCU, retirée à la désinstallation) : « Ouvrir avec RLE Archive » et « Extraire ici avec RLE Archive » sur .zip .7z .tar .gz .xz .tgz .001 ; « Compresser avec RLE Archive (zip) » sur tout fichier et dossier (profil *universal*). La GUI s'ouvre sur le fichier passé en argument ; `rle extract` sans destination extrait à côté de l'archive (jamais d'écrasement) ; `rle --pause` garde la console ouverte.
- **Portable** : `RLE-Archive-0.0.1-windows-x64-portable.zip` — 5121853 octets, SHA-256 `fb145350633c2c0719b4824ac741a7c20cb97463886f0a932268732d8e6c534f` (fichier `.sha256` à côté). Contient GUI, CLI, `shell-integration.ps1` (-Install / -Uninstall, HKCU) et LISEZMOI. Mesuré : le zip se décompresse, `rle.exe` et la GUI démarrent sans installation, `-Install` puis `-Uninstall` ne laissent aucune clé.
- **Tests Windows** (`tests/windows/test-install.ps1`, rejouable) : **22 contrôles PASS, 0 échec** — installation silencieuse dans un dossier temporaire avec espaces et accents (`rle inst tést`), réinstallation par-dessus (une seule entrée de désinstallation, fichier utilisateur conservé), fichiers, entrées de registre, exécution réelle des verbes enregistrés (compresser un dossier → zip validé par 7-Zip ; extraire → fichier identique), démarrage de la GUI avec un fichier en argument, désinstallation silencieuse, dossier et clés supprimés.
- **GUI réelle (build release installée)**, pilotée via le port de débogage WebView2 : archive passée en argument ouverte (en-tête + lignes), et IPC réels OK : `startup_path`, `list_profiles`, `preview_entry`, `list_dir`, `extract_selected`, `bench_inputs` (7 lignes vérifiées), `list_archive` avec `PASSWORD_REQUIRED` / `WRONG_PASSWORD` / bon mot de passe. (Vérifie aussi les Phases 06–07 dans la vraie fenêtre.)
- Tests : Rust 46/46, UI 33/33, clippy propre, matrice moteur inchangée.

## Non fait / limites (ne pas déclarer fait)
- **Binaires NON signés** (pas de certificat) : SmartScreen peut avertir. Pas de signature Authenticode.
- **Windows 11 : menu contextuel moderne non fourni** — les entrées sont dans « Afficher plus d'options » (menu classique). Le nouveau menu exigerait une extension COM `IExplorerCommand` (non faite).
- **Aucune association de fichiers par défaut** (RLE n'est pas défini comme application par défaut) ; pas d'icônes de type de fichier ; pas de miniatures.
- Multi-sélection dans l'Explorateur : un lancement par fichier (comportement des verbes classiques).
- Testé uniquement sur **cette machine** (Windows 11, WebView2 déjà présent, utilisateur courant) ; pas testé : Windows 10, machine vierge sans WebView2 (l'installateur ne l'embarque pas), installation par machine (administrateur), mise à jour depuis une version *différente* (seule la réinstallation de la même version est testée), installation interactive (assistant), ARM64, x86. Chemins avec espaces/accents : testés (dossier d'installation et verbes).
- Désinstallation silencieuse : le dossier de données WebView2 (`%LOCALAPPDATA%\fr.rle.archive`) n'est pas supprimé.
- NSIS 3.13 a été **téléchargé automatiquement par Tauri** depuis GitHub (vérification de hachage par Tauri) lors du premier build d'installateur.
- Pas de MSI (WiX non installé), pas de CI exécutée, pas de publication.