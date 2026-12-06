# Audit final (jalon 0.9.0, candidat à la version 1.0)

Date : 2026-12-06. Portée : dépôt `courgettes975/rle-archive`, commit de la Phase 11.

## 1. Sécurité du code
| Contrôle | Résultat | Preuve |
|---|---|---|
| `cargo audit` backend | 0 vulnérabilité | exécution locale + CI (security.yml) |
| `cargo audit` src-tauri (GUI) | 0 vulnérabilité ; 1 avertissement « non maintenu » (chrono, RUSTSEC-2026-0543, dépendance transitive de Tauri) | idem |
| `npm audit` | 0 | exécution locale |
| `cargo deny check licenses` | OK (backend, src-tauri avec MPL-2.0 autorisée) | CI |
| gitleaks | 0 secret | CI |
| `unsafe` dans le code propre | aucun (`grep`) | |
| `clippy -D warnings` | propre | |
| Chemins malveillants (zip-slip, `..`, absolus, liens, noms réservés Windows, bombes) | rejetés, code de sortie 3 | SEC-001…015 PASS |
| Annulation / nettoyage partiel / archive source intacte | testé (10 tests d'intégration) | cancel_and_robustness.rs |
| Faux positifs d'intégrité | 0 sur fuzz (zip, zip+mdp, 7z, 7z+mdp, tar.gz, tar.xz) | integrity_fuzz.py |
| Fuzz : défaut réel trouvé et corrigé | tar.gz/xz : trailer non lu → corruption non détectée | commit « drain_trailer » |

## 2. Défauts connus (non bloquants pour un RC, à lire avant 1.0)
1. **TAR simple** : aucun contrôle d'intégrité des données dans le format (avertissement affiché ; 86/132 altérations non détectables).
2. **Réparation** : ZIP chiffré non supporté ; TAR/GZ/XZ non réparables ; 7z limité aux en-têtes/entrées récupérables.
3. **Modification d'archive** : extrait en clair dans un dossier temporaire (archives chiffrées incluses).
4. **7z moins performant que 7-Zip** (voir BENCHMARK_ANALYSIS.md).
5. **LZMA2** : un très gros bloc unique en décodage ne peut pas être interrompu en cours de bloc.
6. Une seule opération à la fois (pas de file d'attente ni pause).
7. Binaires **non signés** (Windows SmartScreen, macOS Gatekeeper, .deb) ; pas de MSI ; pas de menu contextuel moderne Windows 11 (entrée dans « Afficher plus d'options »).
8. `chrono` non maintenu (transitif Tauri).

## 3. Écarts avec la demande initiale
RAR : hors périmètre (décision utilisateur) → 20 scénarios N/A. Aucune lecture/écriture RAR.

## 4. Non vérifié (ne pas affirmer)
GUI sur un vrai Mac et un vrai bureau Debian ; ouverture Finder macOS ; Windows 10/ARM64 ; Debian 13 GUI ; signature/notarisation ; interopérabilité autre que 7-Zip ; fuzzing longue durée.
