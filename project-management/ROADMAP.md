# Roadmap Compact

| Phase | Intitulé | Jalon | Statut |
|---|---|---|---|
| 01 | Audit et recherche GitHub | | EN COURS (audit env. fait ; GitHub/licences à faire) |
| 02 | Architecture et fondations | | EN VALIDATION |
| 03 | Moteur compression/réparation initial | | EN VALIDATION (ZIP, 7z, TAR, GZIP, XZ faits) |
| 04 | Interface graphique MVP | 0.1 | EN VALIDATION (GUI MVP ; dialogues natifs non testés) |
| 05 | Gestion et réparation avancées | | EN VALIDATION (réparation 7z, volumes .001, ajout/suppression) |
| 06 | Chiffrement et sécurité | 0.5 | EN VALIDATION (AES-256 zip/7z, mot de passe sans fuite) |
| 07 | Fonctions avancées | | EN VALIDATION (profils, smart, benchmark, favoris, aperçu, double panneau ; file/annulation de tâches NON faites) |
| 08 | Intégration Windows | | EN VALIDATION (NSIS utilisateur, portable, menu contextuel classique ; non signé) |
| 09 | Compatibilité macOS | PHASE-09-VALIDATION.md | EN VALIDATION (CI macOS Intel+ARM vert ; non testé sur Mac réel) |
| 10 | Compatibilité Debian | 0.9 — PHASE-10-VALIDATION.md | EN VALIDATION (Docker + CI Debian 12/13 verts ; GUI non observée) |
| 11 | Audit et validation finale | 1.0 candidat 0.9.0 — PHASE-11-VALIDATION.md | EN VALIDATION (audit, QA, 75 scénarios, benchmarks faits ; 1.0 non déclarée : non signé, GUI Mac/Debian non observée) |
| 12 | Packaging et déploiement | 1.0 | NON COMMENCÉE |

Aucune phase n'est validée sans preuve de test.

> Renommage : le produit s'appelle désormais **Compact** (anciennement « RLE Archive »). Les rapports de phases 02-10 gardent l'ancien nom (noms d'artefacts et hashes d'époque). CLI : `compact-cli` (pas `compact`, déjà pris par l'outil Windows `compact.exe`).
