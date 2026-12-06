# PHASE-09 — Compatibilité macOS (Intel + Apple Silicon)

Statut : **EN VALIDATION — CI vert sur runners GitHub macOS** (Intel `macos-15-intel`, Apple Silicon `macos-latest`) ; aucun test sur un vrai Mac, aucune observation de la GUI.

## Résultat CI (run 47662849381 puis 47663477715, dépôt public courgettes975/rle-archive)
- Le premier run a échoué *uniquement* à cause d'une erreur de mon workflow (ordre des arguments de `rle create`), après `cargo test` réussi sur les 2 architectures. Corrigé ; second run : **success** sur Intel et Apple Silicon : `cargo test`, CLI release, fumée create/test/extract, tests UI, `tauri build` (.app + .dmg non signés, artefacts `rle-archive-macos-intel` / `-apple-silicon`).
- Donc le bloc `cfg(target_os = "macos")` de `lib.rs` **compile** sur les deux architectures (build Tauri). Son comportement (`RunEvent::Opened`) reste **non testé**.
- Auparavant (local Windows) : non compilable (pas de `cc`/SDK).

## Réalisé (et ce qui l'a prouvé)
- **Audit de portabilité du code** (lecture + recherche) : aucun `cfg(windows)`, aucun chemin Windows en dur dans `rle-core` / `rle-cli` ; `sanitize_entry_path` traite déjà `\` et `C:` comme hostiles sur toutes les plateformes ; liens symboliques lus par `symlink_metadata` (jamais suivis). Les seuls `.exe` étaient dans `tauri.conf.json` → déplacés.
- **Configuration Tauri par plateforme** (fusion automatique Tauri 2) :
  `tauri.conf.json` (commun, `targets: "all"`) + `tauri.windows.conf.json` (NSIS + `rle.exe`) + `tauri.macos.conf.json` (`app`, `dmg`, `rle` embarqué, macOS ≥ 11.0, icônes `.icns`, associations de fichiers *Viewer* pour zip/7z/tar/gz/xz/tgz/001) + `tauri.linux.conf.json` (voir Phase 10).
  **Vérifié côté Windows** : après ce découpage, `npx tauri build` produit toujours l'installateur NSIS et `tests/windows/test-install.ps1` reste PASS (voir fin de document).
- **Ouverture depuis le Finder** : sur macOS le fichier n'arrive pas par `argv` mais par `RunEvent::Opened`. Ajout dans `src-tauri/src/lib.rs` (bloc `#[cfg(target_os = "macos")]`, stockage + évènement `rle://open-file`) et d'un abonnement côté UI (`api.onOpenFile`, branché dans `App.tsx`, mocké dans les tests ; UI 33/33, `tsc` propre). **Le bloc `cfg(macos)` n'est PAS compilé** (voir ci-dessous) : écrit d'après l'API Tauri 2, à valider.
- **Workflow CI** `.github/workflows/macos.yml` : matrice Intel (`macos-15-intel`) + Apple Silicon (`macos-latest`) ; `cargo test`, CLI release + test de fumée (create/test/extract), tests UI, `tauri build` (.app + .dmg), SHA-256, artefacts. **Jamais exécuté.** Les étiquettes de runners sont à confirmer au premier run (les images évoluent ; `macos-13` est retiré).
- Cibles Rust `x86_64-apple-darwin` et `aarch64-apple-darwin` ajoutées via `rustup` (téléchargement officiel).

## Tentative de vérification et échec honnête
`cargo check --target aarch64-apple-darwin` : **échoue ici** — `liblzma-sys` (via `xz`/7z) et `objc2-exception-helper` (Tauri) compilent du C et il n'y a ni `cc`/`clang` ni SDK macOS (non redistribuable hors Mac). Le bloc macOS de `lib.rs` n'a donc jamais été vu par un compilateur.

## Non fait / à faire sur un vrai Mac ou le CI
- Lancer le `.app`/`.dmg` sur un vrai Mac (le CI ne fait que construire).
- Vérifier le bloc `RunEvent::Opened` (double-clic .zip, « Ouvrir avec », fichier déposé sur l'icône du Dock, appli déjà ouverte).
- Binaire *universal* (`universal-apple-darwin`) : non préparé (CLI + GUI séparés par architecture seulement).
- **Signature Developer ID + notarisation** : non faites (compte Apple Developer requis → secrets CI). Sans elles Gatekeeper bloque le `.dmg` téléchargé (clic droit → Ouvrir).
- Sémantique APFS : système de fichiers **insensible à la casse** par défaut → deux entrées `A.txt`/`a.txt` d'une archive entrent en collision à l'extraction (le refus d'écrasement `create_new` l'empêche d'écraser, mais le message/le comportement n'est pas testé) ; noms Unicode NFD (accents décomposés) non testés ; attributs étendus, resource forks, `._*` AppleDouble non traités.
- Droits Unix (mode, exécutable) non restaurés à l'extraction ; liens symboliques refusés (choix de sécurité).
- Intégration Finder (Services/Quick Actions « Compresser avec RLE »), icône de document, thème sombre natif : non faits.
- Pas d'installateur `.pkg`, pas de Homebrew cask.

## Critère de sortie (partiellement atteint)
`macos.yml` vert sur les deux architectures : OUI. Test manuel d'ouverture Finder consigné : NON. Reste donc **EN VALIDATION**.

## Preuve côté Windows après le découpage de configuration
`npx tauri build` reconstruit l'installateur NSIS (3.07 MiB) et `tests/windows/test-install.ps1` : **0 échec** (22 contrôles). Tests : UI 33/33, `tsc` propre, `cargo check` (Tauri, Windows) OK.
