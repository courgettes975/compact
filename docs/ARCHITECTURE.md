# Architecture (Phase 02)

```
frontend/ (React + TypeScript + Vite)  --IPC-->  frontend/src-tauri (Tauri 2)  --appelle-->  backend/compact-core
                                                                                      CLI: backend/compact-cli (binaire `compact-cli`)
```

- **compact-core** (Rust, sans GUI) : erreurs, détection de format par signature, limites de sécurité (`Limits`), validation des chemins d'entrées (`sanitize_entry_path`, `safe_join`). Les moteurs ZIP/7z/TAR/etc. et la réparation arrivent en Phase 03 (module `archive_repair`).
- **compact-cli** : binaire `compact-cli`, commande `detect` pour l'instant.
- **src-tauri** : projet Cargo indépendant (hors workspace backend), une commande IPC `detect_format`, permissions minimales (`core:default`), CSP restrictive.
- **frontend** : squelette d'UI (barre latérale, barre d'outils, zone de dépôt), i18n FR (défaut) / EN.

Écart vs prompt : `backend/` est un workspace de deux crates (`compact-core`, `compact-cli`) plutôt qu'un crate unique avec `src/` et `tests/`.

Principes : le moteur fonctionne sans interface ; toute archive est hostile ; aucune modification d'une archive originale ; aucun résultat simulé.
