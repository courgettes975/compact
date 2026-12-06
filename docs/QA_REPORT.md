# Rapport QA (jalon 0.9.0)

Toutes les valeurs proviennent d'exécutions réelles ; rejouables avec les commandes ci-dessous.

| Suite | Commande | Résultat |
|---|---|---|
| Rust unitaires + intégration | `cd backend && cargo test` | 48 unitaires + 10 intégration : OK |
| Clippy | `cargo clippy --all-targets -- -D warnings` | 0 avertissement |
| Interface | `cd frontend && npm test` | 35/35 |
| Matrice Python | `pytest tests/archive_repair` | 55/55 |
| Matrice 75 scénarios | `python tests/archive_repair/matrix.py` | moteur 55 PASS, 20 RAR N/A ; fixtures 49 PASS / 6 N/A (voir SCENARIOS_75_REPORT.md) |
| Fuzz intégrité | `python tests/archive_repair/integrity_fuzz.py` | 0 faux positif (6 formats) |
| Debian 12/13 | `tests/debian/docker-test.sh` ; CI debian.yml | OK |
| Paquet .deb | `tests/debian/docker-deb.sh` | installation/désinstallation OK en conteneur vierge |
| Disque plein | `tests/debian/disk-full.sh` | erreur propre, pas de résidu |
| Installateur Windows | `tests/windows/test-install.ps1 -Setup <0.9.0>` | 22/22 (install, mise à jour, verbes, désinstallation) |
| CI GitHub | build, test, security, macos (Intel+ARM), debian | vert au commit précédent ; à reconfirmer sur le commit Phase 11 |

## Défaut bloquant
Aucun connu. Défaut critique corrigé pendant la phase : faux négatif d'intégrité tar.gz/xz (trouvé par le fuzz).

## Limites de la QA
Scénarios écrits par l'équipe ; pas de corpus du monde réel ; pas de test utilisateur ; GUI vérifiée par pilotage automatisé uniquement sous Windows.
