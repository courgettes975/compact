# PHASE-10 — Compatibilité Debian (jalon 0.9)

Statut : **EN VALIDATION** — Debian 12 et 13 amd64 testés *dans des conteneurs Docker* (pas sur une machine/VM Debian réelle avec bureau).

## Réalisé et mesuré (rejouable : `tests/debian/docker-test.sh [image]`, `tests/debian/docker-deb.sh`)
- **Backend (rle-core + CLI)** : Debian 12 *bookworm* et Debian 13 *trixie* (rustc 1.100.1, via rustup dans le conteneur) — `cargo test --release` : **46/46 PASS** sur chacune ; CLI release : `create` + `test` OK pour zip, 7z, tar, tar.gz, tar.xz ; archive 7z chiffrée (profil `secure`, mot de passe via `--password-env`) créée puis extraite. Nom avec accent (`café.txt`) conservé.
- **Paquet `.deb` Tauri** construit dans Debian 12 (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, node 22) : `RLE Archive_0.0.1_amd64.deb`, **5 970 980 octets, SHA-256 `09f4dd57734f74858a2f48dc1ef6be6fcac9b6136df3f246af2b728d2d66fe54`**. Dépend de `libwebkit2gtk-4.1-0, libgtk-3-0`. Installe `/usr/bin/rle` (CLI) et `/usr/bin/rle-archive-app` (GUI) + entrée de menu.
- **Installation dans un conteneur Debian 12 vierge** (`apt install ./….deb`, dépendances résolues par apt) : `dpkg -s` OK ; `rle --version` → `rle 0.0.1` ; `create`/`test`/`extract` d'un fichier `café.txt` OK ; **la GUI (`rle-archive-app archive.zip`) sous Xvfb reste en vie 8 s** ; `apt remove` retire `/usr/bin/rle` et la GUI.
- Configuration : `tauri.linux.conf.json` (cible `deb`, fichier `/usr/bin/rle`, associations *Viewer* zip/7z/tar/gz/xz/tgz, catégorie Utility).
- Workflow `.github/workflows/debian.yml` (Debian 12 + 13 en conteneurs, tests Rust + UI, `tauri build`, SHA-256, artefact) : **exécuté sur GitHub Actions, success** (run 47662853318, ~6 min). Les `.deb` Debian 13 y sont donc aussi construits (mais non installés/lancés).

## Non fait / limites (ne pas déclarer fait)
- **Pas de test sur une vraie machine ou VM Debian avec session graphique** : la GUI n'a été vérifiée que « le processus ne plante pas sous Xvfb » — ni rendu, ni clics, ni glisser-déposer, ni boîtes de dialogue GTK, ni Wayland, ni ouverture via le gestionnaire de fichiers n'ont été observés.
- Les 33 tests UI et la matrice Python ne tournent pas dans ces conteneurs (seulement Rust + CLI + .deb). Les tests du backend ont été faits sur la copie du dépôt, Docker sur Windows (WSL2) — pas sur ext4 natif hôte.
- `.deb` **amd64 seulement** ; arm64, i386, armhf non traités. Debian 13 : backend seulement (le `.deb` n'a été construit que sous Debian 12).
- `.deb` **non signé**, pas de dépôt APT, pas de `Depends` testées au-delà de 12 ; nom `rle` dans `/usr/bin` non vérifié contre les conflits Debian ; pas de page de manuel, changelog Debian ni `copyright` conformes à la charte Debian (donc paquet *non prêt pour archive Debian officielle*).
- Association de fichiers (`.desktop` MimeType) générée mais **non vérifiée** ; pas d'intégration Nautilus/Dolphin/Thunar (« Compresser avec RLE »).
- Pas d'AppImage, Flatpak, Snap, RPM.
- Tauri a téléchargé un plugin GStreamer (hash vérifié par Tauri) pendant le bundling ; les images Docker `debian:12-slim` / `debian:trixie` étaient déjà présentes ; apt/rustup/node ont téléchargé leurs paquets dans les conteneurs (rien d'installé sur l'hôte hors cibles `rustup` macOS de la Phase 09).
- Comportement Unix non traité : droits/propriétaires non restaurés, liens symboliques refusés, **un nom de fichier Linux contenant `\` est réécrit avec `/`** à l'extraction (choix de sécurité du nettoyeur de chemins : `\` = séparateur).
- Jalon 0.9 : aucune publication de release ; D6 (licence) tranchée par l'utilisateur : MIT (fichier LICENSE, `license = "MIT"` dans les Cargo.toml). Dépôt public sans release.
