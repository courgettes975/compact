# Rapport des 75 scénarios

Détail ligne par ligne, régénéré à chaque exécution : [REPAIR_TEST_MATRIX.md](REPAIR_TEST_MATRIX.md) (`python tests/archive_repair/matrix.py`).

| Groupe | Nombre | Résultat moteur Compact (exécution réelle) |
|---|---|---|
| ZIP-001..020, 7Z-001..020 | 40 | PASS |
| SEC-001..015 | 15 | PASS (dont SEC-008/009/010/012/013/014 implémentés en Phase 11 ; SEC-010 via Docker : `COMPACT_MATRIX_DOCKER=1`) |
| RAR-001..020 | 20 | N/A — hors périmètre (décision utilisateur) |
| **Total** | **75** | **55 PASS, 0 FAIL, 0 NOT RUN, 20 N/A** |

Fixtures validées par l'oracle 7-Zip : 49 PASS ; 6 N/A (scénarios sans archive : SEC-008, 009, 010, 012, 013, 014).
Limite : les scénarios sont écrits par nous ; ils ne remplacent pas un corpus d'archives du monde réel ni un fuzzing de longue durée.
