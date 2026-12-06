# PHASE-07 — Validation (2026-12-06)

Statut : EN VALIDATION — livrables faits sauf file d'attente/annulation des tâches ; voir « Non fait ».

## Réalisé et mesuré
- **Profils** (`rle_core::profile`) : 6 profils intégrés (max = 7z 9, fast = tar.gz 1, longterm = tar.xz 9, universal = zip 6 + smart, secure = 7z 6 + mot de passe obligatoire, quickbackup = zip 1 + smart) + **profils personnalisés** JSON (`--profile-file`, validés : format, niveau 0-9, taille bornée ; un profil « chiffré » n'embarque jamais de mot de passe). CLI `rle profiles`, `rle create --profile NOM`.
- **Niveau de compression** 0-9 (`--level`) pour zip, 7z, tar.gz, tar.xz (testé : niveau 9 ≤ niveau 1 en taille, relecture OK).
- **Compression « intelligente »** (`--smart`, ZIP) : les fichiers déjà compressés (jpg, png, mp4, zip, pdf, docx…, liste fixe d'extensions) sont stockés sans recompression. Testé : `.jpg` en Stored, `.txt` en Deflated. Heuristique par extension seulement.
- **Benchmark** (`rle bench <éléments> --runs N`, GUI « Comparer les algorithmes ») : 7 candidats (zip 1/6/9, 7z 1/6, tar.gz 6, tar.xz 6), N créations chronométrées → médiane/min/max, taille, ratio, relecture complète de l'archive (`verified`). N'écrit que dans un dossier temporaire (vérifié : aucun fichier laissé). Exemple mesuré ici (180 318 octets) : tar.xz 25,5 % en 96 ms, 7z 6 33,7 % en 235 ms, zip 6 35,4 % en 28 ms.
- **Favoris** (GUI, localStorage : chemins seulement) ; **historique** et **gestionnaire de tâches** (déjà présents, Phase 04).
- Archives créées par profil : « Everything is Ok » avec 7-Zip (max, fast, longterm, universal, quickbackup, secure avec mot de passe) ; `secure` sans mot de passe → code 4, aucun fichier créé.
- **Prévisualisation** (`ops::preview`, CLI `rle preview F ENTRÉE`, GUI bouton « Aperçu ») : ≤ 64 Kio lus dans UNE entrée (zip, 7z, tar*, avec mot de passe), rien n'est écrit ; texte UTF-8 ou hexdump si binaire ; « tronqué » signalé. Testé sur les 5 formats + chiffrés + mauvais mot de passe + entrée absente.
- **Double panneau** (GUI) : gauche = contenu de l'archive (cases à cocher), droite = dossier du disque (navigation, parent). « Copier la sélection → ici » (`ops::extract_selected`, CLI `rle extract --only`) : extraction sûre dans un dossier temporaire puis copie de la sélection SANS écraser ; « ← Ajouter à l'archive » = `modify` (nouvelle archive). Testé : sélection partielle, non-écrasement, `..` refusé, sélection vide refusée.
- Tests : Rust **46/46**, UI **32/32** (avant le double panneau : Rust 43/43, clippy `-D warnings` propre ; UI **30/30** ; `tsc` propre ; Tauri `cargo check` OK ; matrice moteur inchangée **49 PASS / 6 NOT RUN / 0 FAIL**.

## Non fait (ne pas déclarer fait)
- **Gestionnaire de tâches** : une seule opération à la fois, pas de file ni pause. **Annulation ajoutée en Phase 11** (module `rle_core::cancel`, Ctrl-C du CLI → code 5, bouton « Annuler » de la GUI) ; voir PHASE-11-VALIDATION.md.
- Aperçu : pas d'image/PDF rendus (texte ou hexadécimal seulement) ; 16 Kio dans la GUI. Double panneau : pas de glisser-déposer entre panneaux ; copie sélective = extraction complète temporaire (espace disque ≈ contenu décompressé) ; pas de tri/colonnes ; testés avec backend simulé côté GUI.
- Benchmark : mesures **non reproductibles bit à bit** (dépendent de la machine et de sa charge) ; on rapporte min/max, pas un intervalle statistique ; pas de benchmark sur gros volumes ni de comparaison avec 7-Zip/zstd ; pas de niveaux 0-9 complets ni d'autres algorithmes (zstd, bzip2…).
- « Compression intelligente » = liste d'extensions ; pas d'analyse d'entropie ; pas pour 7z/tar. Le niveau ne s'applique pas au tar non compressé.
- Profils : pas d'éditeur dans la GUI (profils intégrés seulement) ; les profils personnalisés passent par la CLI.
- « Interface réactive » : opérations hors du fil UI (Phase 04) mais non mesurée sur grosses archives ; GUI non revérifiée dans la vraie fenêtre (exe de debug non reconstruit).
- Favoris : liste de chemins non vérifiée (un chemin supprimé reste affiché jusqu'à l'échec d'ouverture).