# PHASE-11 — Audit et validation finale (candidat 0.9.0 → 1.0)

Statut : **EN VALIDATION** — critères techniques atteints sur les environnements testés ; la 1.0 n'est pas déclarée (voir « Non fait »).

## Livrables
| Livrable | Fichier |
|---|---|
| Audit final | [docs/FINAL_AUDIT.md](../../docs/FINAL_AUDIT.md) |
| Rapport QA | [docs/QA_REPORT.md](../../docs/QA_REPORT.md) |
| Benchmarks + analyse | [Benchmarks/BENCHMARKS.md](../../Benchmarks/BENCHMARKS.md), [docs/BENCHMARK_ANALYSIS.md](../../docs/BENCHMARK_ANALYSIS.md) |
| Matrice de compatibilité | [docs/COMPATIBILITY_MATRIX.md](../../docs/COMPATIBILITY_MATRIX.md) |
| Rapport des 75 scénarios | [docs/SCENARIOS_75_REPORT.md](../../docs/SCENARIOS_75_REPORT.md), [docs/REPAIR_TEST_MATRIX.md](../../docs/REPAIR_TEST_MATRIX.md) |
| Release candidate | artefacts locaux (non publiés) ci-dessous |

## Candidat de version 0.9.0 (artefacts Windows, build locale, non signés, non publiés)
| Artefact | SHA-256 |
|---|---|
| `RLE Archive_0.9.0_x64-setup.exe` (NSIS, 3,07 Mio) | `c54ac747ef9180fbadd55440b2cb560199677fc9bd414e454de970a34be99150` |
| `RLE-Archive-0.9.0-windows-x64-portable.zip` | `dace4c795f0ac22ccbb2a5aba022ea6dceb89b9f0c5356a94f081eb398034113` |
`rle --version` → `rle 0.9.0`. Les `.dmg` (macOS) et `.deb` (Debian) du RC sont produits par la CI (artefacts de workflow), non téléchargés ici. Aucun tag, aucune release GitHub créés : **autorisation de l'utilisateur requise**.

## Critères de validation
| Critère | État | Preuve |
|---|---|---|
| Tests critiques passent | ✅ | QA_REPORT.md (58 Rust, 35 UI, 55 pytest, matrice 55/55, install 22/22) |
| Aucun défaut bloquant connu | ✅ (connu) | FINAL_AUDIT.md §2 : limites documentées, aucune bloquante |
| Aucun faux positif d'intégrité | ✅ sur le fuzz réalisé | integrity_fuzz : 0 sur 6 formats ; TAR simple = limite du format |
| Documentation cohérente | 🟡 | docs mises à jour ; relecture humaine non faite |

## Travail du moteur fait en début de phase
Annulation coopérative (CLI Ctrl+C code 5, GUI bouton Annuler), nettoyage des sorties partielles, SEC-008/009/010/012/013/014 implémentés, correction de l'intégrité tar.gz/xz.

## Non fait / à ne pas déclarer fait
- **1.0 non déclarée** : pas de signature de code (Windows/macOS/.deb), pas de notarisation, pas de MSI.
- GUI jamais observée sur un vrai Mac ni un bureau Debian ; Windows 10/ARM64 non testés.
- 7z RLE nettement moins performant que 7-Zip (ratio et vitesse).
- Interopérabilité vérifiée avec 7-Zip uniquement ; pas de fuzz longue durée ; pas d'audit de sécurité externe.
- Réparation limitée (ZIP chiffré, TAR/GZ/XZ non réparables).
- Pas de release GitHub : décision de publication = utilisateur.
