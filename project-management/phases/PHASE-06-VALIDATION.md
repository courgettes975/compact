# PHASE-06 — Validation (2026-12-06)

Statut : EN VALIDATION — chiffrement AES-256 ZIP et 7z, gestion du mot de passe sans fuite ; limites ci-dessous.

## Réalisé et mesuré
- **Chiffrement AES-256** : ZIP (`zip` 9.9, AES-256) et 7z (`sevenz-rust2`, AES256-SHA256 + LZMA2, **en-tête chiffré** : noms de fichiers masqués). Création, liste, test, extraction, diagnostic, modification (le chiffrement est conservé) passent par `rle_core::ops`, commun à CLI et GUI.
- **Interopérabilité mesurée avec 7-Zip** : archives chiffrées par 7-Zip lues par RLE (ZIP-009, 7Z-008 PASS) ; archives créées par RLE (zip et 7z) déclarées « Everything is Ok » par `7z t -p…` ; mauvais mot de passe refusé par 7-Zip aussi.
- **Mot de passe** : type `Secret` (mémoire effacée à la libération, `Debug` = `Secret(***)`). CLI : jamais en argument — `--password-env NOM`, `--password-file F` ou `--password-stdin` (une seule source). GUI : champ `type=password`, état React en mémoire seulement (jamais localStorage/historique/journal) ; côté Tauri, converti aussitôt en `Secret`.
- **Erreurs distinctes** : « mot de passe requis » / « incorrect » ≠ « archive corrompue ». CLI : code de sortie **4**. IPC : chaînes stables `PASSWORD_REQUIRED` / `WRONG_PASSWORD`.
- **Mauvais mot de passe 7z en cours d'extraction** : le fichier partiel est supprimé ; aucun fichier ne reste (corrigé après un FAIL mesuré sur 7Z-009).
- Refus explicites : mot de passe sur tar/tar.gz/tar.xz ; réparation d'un ZIP chiffré.
- **Tests** : Rust **37/37**, clippy `-D warnings` propre ; UI **27/27** (invite de mot de passe, mauvais mot de passe, pas de fuite dans historique/stockage, création chiffrée, tar désactivé) ; `tsc` propre ; `cargo check` Tauri OK.
- **Matrice (hors RAR)** : moteur **49 PASS / 6 NOT RUN / 0 FAIL** (avant : 45/10/0). Nouveaux PASS : ZIP-009, ZIP-010, 7Z-008, 7Z-009 (code 4, aucun fichier écrit, secret absent de la sortie). pytest 55/55.

## NOT RUN restants
SEC-008 (pas de scénario dédié « secret dans les journaux » : vérifié seulement dans ZIP-010/7Z-009 et tests unitaires), SEC-009 (annulation), SEC-010 (disque plein), SEC-012 (fichiers temporaires), SEC-013 (interruption), SEC-014 (concurrence).

## Non fait / limites (ne pas déclarer fait)
- **ZipCrypto (ancien chiffrement ZIP) non pris en charge** ; seul AES-256 est écrit et lu. Autres chiffrements 7z (hors AES) non testés.
- **Aucune garantie de mémoire sécurisée au-delà de l'effacement de `Secret`** : le mot de passe transite en clair dans la mémoire du processus, dans le JS de la webview et par l'IPC Tauri ; des copies intermédiaires des bibliothèques (`zip`, `sevenz-rust2`) ne sont pas maîtrisées ; pas de `mlock`, pas de protection contre un vidage mémoire ou swap.
- Variable d'environnement et fichier de mot de passe : leur protection relève du système d'exploitation de l'utilisateur.
- Un 7z chiffré corrompu et un mauvais mot de passe sont **indistinguables** (même message, comme 7-Zip).
- Réparation d'un ZIP/7z chiffré non prise en charge ; modification d'une archive chiffrée = extraction temporaire **en clair** dans un dossier temporaire (supprimé ensuite, mais présent sur disque pendant l'opération).
- Pas de génération/évaluation de robustesse du mot de passe, pas de gestionnaire de clés, pas de chiffrement par clé publique.
- GUI : champ mot de passe testé avec backend simulé ; non revérifié dans la vraie fenêtre Tauri (exe de debug non reconstruit) ; dialogues natifs non testés à la main.
- Mesuré avec 7-Zip comme seul oracle.