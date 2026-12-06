# PHASE-04 — Validation (2026-12-06)

Statut : EN VALIDATION (jalon 0.1 candidat). Non VALIDÉE : voir « Non vérifié ».

## Réalisé et mesuré
- **Façade `rle_core::ops`** : une opération = un appel (list, test, diagnose, extract, create, repair), moteur choisi par format détecté, JSON uniforme. 2 tests Rust (aller-retour des 5 formats de création ; ZIP tronqué → réparable, original octet pour octet inchangé).
- **Tauri 2** : 7 commandes IPC (`detect_format`, `list_archive`, `test_archive`, `diagnose_archive`, `extract_archive`, `create_archive`, `repair_archive`), exécutées hors du fil UI (`spawn_blocking`). Plugin dialog (sélecteurs fichier/dossier/enregistrer).
- **Interface React** : accueil + archives récentes, vue archive (liste filtrable, tailles lisibles, badge format), création (fichiers/dossiers, formats zip/7z/tar/tar.gz/tar.xz), tâches, historique, thèmes Auto/Clair/Sombre (suit le système, mémorisé), FR/EN, glisser-déposer natif (ouvre l'archive ou ajoute à la création), boutons bloqués pendant une opération, erreurs visibles (`role=alert`), refus de sécurité listés.
- **Garde-fous UI** : réparation = diagnostic d'abord, jamais d'écriture si intact ou non réparable, sortie toujours vers un NOUVEAU fichier ; extraction dans `<dossier choisi>/<nom archive>`, aucun écrasement (moteur).
- **Tests** : Rust 28/28 (rle-core), clippy `-D warnings` propre ; UI vitest **21/21** (i18n complétude fr/en, thème, formats de chemins/tailles, 12 scénarios d'interface avec backend simulé) ; `tsc --noEmit` propre.
- **Build Windows réel** : `tauri build --debug --no-bundle` → `rle-archive-app.exe` (18,9 Mo, x64, debug).
- **Test IPC réel** : application lancée, commandes appelées depuis la vraie page (WebView2, protocole CDP) : detect/list/test/diagnose/extract OK sur ZIP et TAR.GZ ; 2e extraction → fichiers refusés « existe déjà (non écrasé) », rien écrasé ; chemin inexistant → erreur lisible. Changement de thème via la vraie page OK. Captures d'écran clair/sombre relues.

## Non vérifié (ne pas déclarer fait)
- **Boîtes de dialogue natives** (Ouvrir, Enregistrer, Dossier) : jamais cliquées en réel ; seulement simulées dans les tests UI.
- **Glisser-déposer natif** réel : seulement simulé (callback injecté).
- Pas d'installateur ni de version portable (build `--no-bundle`, debug). Pas de signature. Pas de test sur Windows ARM64, macOS, Linux.
- Pas de barre de progression ni d'annulation (opération = « en cours » puis résultat). Gros fichiers : opération bloquante côté moteur.
- Pas de mot de passe/chiffrement (Phase 06), pas d'archives multivolumes (Phase 05), pas d'ajout/suppression/modification dans une archive existante.
- Liste limitée à 2000 lignes affichées (filtre disponible) ; pas de virtualisation.
- Accessibilité : rôles/labels de base seulement, pas d'audit lecteur d'écran ni de contraste mesuré.
- Les chemins viennent de la fenêtre sans liste blanche (application de bureau, comportement voulu) ; le CSP est restrictif (`default-src 'self'`).
- La CLI garde sa propre répartition par format (la façade `ops` sert la GUI) : à unifier plus tard.
- CI GitHub jamais exécutée.

## Décision attendue
Licence du projet (D6) toujours non tranchée.
