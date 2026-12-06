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
| `Compact_0.9.0_x64-setup.exe` (NSIS, 3,07 Mio) | `c54ac747ef9180fbadd55440b2cb560199677fc9bd414e454de970a34be99150` |
| `Compact-0.9.0-windows-x64-portable.zip` | `dace4c795f0ac22ccbb2a5aba022ea6dceb89b9f0c5356a94f081eb398034113` |
`compact-cli --version` → `compact-cli 0.9.0`. Les `.dmg` (macOS) et `.deb` (Debian) du RC sont produits par la CI (artefacts de workflow), non téléchargés ici. Aucun tag, aucune release GitHub créés : **autorisation de l'utilisateur requise**.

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
- 7z Compact nettement moins performant que 7-Zip (ratio et vitesse).
- Interopérabilité vérifiée avec 7-Zip uniquement ; pas de fuzz longue durée ; pas d'audit de sécurité externe.
- Réparation limitée (ZIP chiffré, TAR/GZ/XZ non réparables).
- Pas de release GitHub : décision de publication = utilisateur.

## Ajouts après le candidat v0.9.0 (non publiés dans la pré-release GitHub)
- **Renommage en « Compact »** : produit, exécutables (`compact-app.exe`, `compact-cli.exe`), crates (`compact-core`, `compact-cli`), variables `COMPACT_*`, installateur `Compact_0.9.0_x64-setup.exe`. Identifiant d'application `fr.compact.app` : une installation « RLE Archive » existante n'est pas remplacée, elle reste à désinstaller à part.
- **Nouveau logo** (`packaging/branding/logo.svg`, icônes régénérées).
- **Format ISO (création seule)** : ISO 9660 niveau 1 + Joliet (noms longs/Unicode). Vérifié : `isovfy` 0 erreur, p7zip extrait à l'identique, montage Windows avec hash identique. Non fait : lecture/extraction ISO dans Compact, Rock Ridge, El Torito (non amorçable), fichiers ≥ 4 Gio, liens symboliques ignorés.
- **Menu clic droit** (fichiers et dossiers) : sous-menu « Compresser avec Compact » → ZIP, 7z, TAR, ISO. Installateur testé 34/34 (2 passages consécutifs ; le test attend désormais la fin du désinstallateur NSIS, qui se relance en arrière-plan : cause probable des échecs intermittents vus avant) (4 verbes exécutés, ISO monté). Menu classique : Windows 11 l'affiche sous « Afficher plus d'options ».
- **Constats** : (1) `7z.exe` avait disparu de `C:\Program Files\7-Zip` ; 7-Zip 26.06 réinstallé (winget) puis matrice rejouée après le renommage : pytest 55/55, moteur 55 PASS, fixtures 49 PASS / 6 N/A, fuzz d'intégrité 0 faux positif. Le renommage automatique avait cassé des identifiants Python (`rle()` → `compact-cli()`), corrigé. (2) Un échec « mise à jour par-dessus » est apparu une fois dans le test d'installation, non reproduit au passage suivant, cause non élucidée.
- **Réglage du niveau de compression (0-9)** dans l'interface, avec texte expliquant les conséquences (taille/vitesse/mémoire, fichiers déjà compressés, compatibilité inchangée, mesure indicative). Bug trouvé et corrigé : ZIP niveau 0 échouait (« Unsupported compression level ») → stockage. Constat documenté : niveau 0 stocke en zip/tar.gz ; en 7z/tar.xz c'est le réglage le plus léger, qui compresse encore. Tests : `backend/compact-core/tests/levels.rs` (3), UI 36.
