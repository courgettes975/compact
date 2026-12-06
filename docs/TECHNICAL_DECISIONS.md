# Décisions techniques

| # | Décision | Statut | Source |
|---|---|---|---|
| D1 | Backend Rust, workspace `backend/` | Retenue | prompt §9 |
| D2 | UI : Tauri 2 + React/TypeScript | Retenue (provisoire, aucune mesure perf/mémoire faite) | docs/QT_VS_TAURI.md |
| D3 | RAR : hors périmètre pour l'instant | Décision utilisateur (2026-12-06) | conversation |
| D4 | Pas de création RAR ; si extraction RAR un jour : licence UnRAR à respecter | Constat | docs/LICENSE_AUDIT.md |
| D5 | Oracle de test : 7-Zip (`7z.exe`) | Retenue | tests/archive_repair/matrix.py |
| D6 | Licence du projet RLE Archive | **À DÉCIDER** (GPL vs permissive ; conditionne les dépendances) | docs/LICENSE_AUDIT.md |
| D7 | Moteurs ZIP/7z : crates Rust permissives (zip, sevenz-rust2, tar, flate2, zstd, bzip2) à évaluer en Phase 03 | Proposée | docs/GITHUB_RESEARCH.md |

Les documents GITHUB_RESEARCH et LICENSE_AUDIT (agent A15) et QT_VS_TAURI (A06) n'ont pas encore été relus par l'orchestrateur.
