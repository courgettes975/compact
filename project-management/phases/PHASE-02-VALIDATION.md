# PHASE-02 — Validation (2026-12-06)

Statut : EN VALIDATION (pas VALIDÉE : CI non exécutée, tests UI absents).

## Mesuré
- `cargo test` backend : 7/7 OK. `cargo clippy -D warnings` : propre.
- CLI : `rle detect` sur ZIP réel -> Zip ; sur non-archive -> erreur, code 2.
- Frontend : `npm run build` OK ; `vitest` 2/2 OK.
- Tauri : `cargo build` OK (debug, 1m29). Lancement : processus vivant 6 s, fenêtre « RLE Archive ». (Build debug pointe sur devUrl:1420, contenu non vérifié.)
- Matrice 55 scénarios (hors RAR) : 49 PASS / 6 N/A oracle ; moteur RLE BLOCKED.

## Non fait / non vérifié
- Workflows GitHub Actions écrits, jamais exécutés (pas de dépôt distant). Job fixtures cible 7z Windows : TODO.
- Aucune IPC front->Tauri appelée depuis l'UI. Aucun test UI.
- Docs A15/A06 non relus. Licence projet à décider.
- Écart : backend = workspace 2 crates.

## Fichiers clés
backend/{Cargo.toml,rle-core,rle-cli}, frontend/{src,src-tauri}, .github/workflows/*, docs/{ARCHITECTURE,TECHNICAL_DECISIONS}.md
