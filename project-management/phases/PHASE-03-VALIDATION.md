# PHASE-03 — Validation (2026-12-06)

Statut : EN VALIDATION — formats ZIP, 7z, TAR, TAR.GZ, TAR.XZ, GZIP, XZ livrés. Reste à valider : ZIP64 réel, interop hors 7-Zip.

## Réalisé et mesuré
- `rle-core` : moteur ZIP (créer, lister, extraire sûr, tester), diagnostic + réparation ZIP (reconstruction par balayage des en-têtes locaux, CRC32 vérifié, original jamais modifié), moteur 7z (créer, lister, extraire sûr, tester, diagnostic d'en-têtes), détection de doublons de noms.
- CLI `rle` : detect, list, create (zip|7z), extract, test, diagnose, repair ; options --json, --max-files/--max-bytes/--max-depth/--max-ratio. Codes : 0 ok, 1 défaut/non intact, 2 erreur, 3 entrées refusées.
- Moteur TAR (`tar_engine`) : TAR, TAR.GZ, TAR.XZ + flux simples GZIP/XZ ; liste, extraction sûre (seuls fichiers/dossiers ; liens, périphériques, `..` refusés et signalés), test (CRC gzip/xz en fin de flux), création. Anti-bombe sur flux réel (budget = min(max_bytes, taille*ratio)). CLI : `--format tar|tar.gz|tar.xz` ; diagnose = lecture complète (pas de réparation).
- Mesuré : aller-retour CLI tar/tar.gz/tar.xz, hash identique ; octet corrompu dans un .tar.gz → CORRUPTED, rc=1. 7-Zip a ouvert les .tar.gz/.tar.xz créés (commande `7z t`, sortie tronquée, pas de vérification stricte du code retour).
- Tests Rust : 26/26 OK ; clippy `-D warnings` propre.
- Matrice 55 scénarios (hors RAR), moteur RLE mesuré : **38 PASS, 17 NOT RUN, 0 FAIL**. pytest 55/55 (NOT RUN toléré, jamais FAIL).
- Défaut trouvé PAR la matrice puis corrigé : la bibliothèque `zip` masque les entrées de même nom (l'extraction perdait la première sans signal). Désormais détecté, signalé, aucune des deux extraite.

## NOT RUN (fonctions non implémentées, pas des succès)
Chiffrement ZIP/7z (ZIP-009/010, 7Z-008/009) → Phase 06 ; multivolume (ZIP-011/012, 7Z-011/012) → Phase 05 ; récupération/réparation 7z (7Z-017/018/019) → Phase 05 ; SEC-008/009/010/012/013/014 (secrets, annulation, disque plein, temporaires, interruption, concurrence).

## Livrables de la phase non faits
- ZIP64 avec EOCD64 réel non testé. TAR sans marque `ustar` (v7 ancien) lu comme flux simple. TAR/GZIP/XZ non ajoutés à la matrice des 75 scénarios.
- Extraction RAR : exclue par décision utilisateur (D3).
- Diagnostic RAR : exclu idem.
- Interopérabilité mesurée seulement avec 7-Zip (oracle) ; pas d'autres outils.

## Limites connues
- Diagnostic/réparation ZIP chargent l'archive en mémoire (≤ 2 Gio).
- Rapport de compression par défaut 1000:1 : un ZIP-bombe Deflate proche de la limite théorique (~1032:1) est refusé de justesse ; le budget total (64 Gio par défaut) est large.
- Noms ZIP non UTF-8 (CP437) décodés en lossy.
- Chaînes de la matrice exécutées sur Windows uniquement ; job CI fixtures toujours à adapter.
