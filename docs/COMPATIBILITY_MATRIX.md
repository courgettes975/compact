# Matrice de compatibilité (état réel au jalon 0.9.0)

Légende : ✅ vérifié par exécution (preuve citée) · 🟡 construit/testé partiellement · ❌ non fait · — hors périmètre.
Rien n'est marqué ✅ sans exécution réelle.

## Plateformes

| Plateforme | Moteur + CLI (tests) | Interface (GUI) | Paquet | Preuve / limite |
|---|---|---|---|---|
| Windows 11 x64 | ✅ 58 tests Rust, matrice 55/55 | ✅ pilotée via WebView2 (build installée), 35 tests UI | ✅ NSIS (utilisateur courant) + portable | test-install.ps1 22/22 ; **non signé** ; pas de Windows 10, ARM64, x86, machine sans WebView2 |
| macOS Intel (macos-15-intel) | ✅ `cargo test` + fumée CLI en CI | 🟡 `tauri build` OK en CI ; jamais lancée | 🟡 `.dmg` non signé construit en CI | run CI 47663477715 ; **pas de test sur un vrai Mac**, pas de notarisation |
| macOS Apple Silicon (macos-latest) | ✅ idem | 🟡 idem | 🟡 idem | idem |
| Debian 12 amd64 | ✅ 58 tests Rust + CLI (Docker et CI) | 🟡 processus vivant sous Xvfb 8 s (rendu non observé) | ✅ `.deb` construit, installé/désinstallé dans conteneur vierge | PHASE-10 ; pas de bureau réel, pas de Wayland |
| Debian 13 amd64 | 🟡 CI debian.yml verte avant Phase 11 (à reconfirmer sur le commit RC) | ❌ non lancée | 🟡 `.deb` construit en CI, non installé | rejouer `tests/debian/docker-test.sh debian:trixie` |
| Debian arm64 / i386 / armhf | ❌ | ❌ | ❌ | non traités |
| RAR (tous OS) | — | — | — | hors périmètre (décision utilisateur) |

## Formats (création / test / extraction / diagnostic / réparation)

| Format | Créer | Tester | Extraire | Diagnostic | Réparer | Chiffrement | Preuve |
|---|---|---|---|---|---|---|---|
| ZIP | ✅ | ✅ (CRC) | ✅ | ✅ | ✅ (récupération par entrées → nouvelle archive) | AES-256 ✅ (réparation d'un ZIP chiffré ❌) | matrice, fuzz 0 faux positif |
| 7z | ✅ | ✅ | ✅ | ✅ | 🟡 (en-tête/entrées récupérables seulement) | AES-256 + en-tête chiffré ✅ | matrice, fuzz |
| TAR | ✅ | 🟡 **aucune somme de contrôle des données dans le format** (avertissement affiché) | ✅ | ✅ structure | ❌ | — | fuzz : 86/132 altérations de données non détectables, signalé |
| TAR.GZ | ✅ | ✅ (CRC32 de fin de flux, corrigé en Phase 11) | ✅ | ✅ | ❌ | — | fuzz 0 faux positif |
| TAR.XZ | ✅ | ✅ | ✅ | ✅ | ❌ | — | fuzz 0 faux positif |
| GZ / XZ simples | ✅ lecture | ✅ | ✅ | ✅ | ❌ | — | tests |
| ISO 9660 + Joliet | ✅ (création seule) | ❌ | ❌ (non lu par le moteur ; Windows/p7zip le lisent) | ❌ | ❌ | — | isovfy sans erreur, p7zip extrait à l'identique, montage Windows OK. Pas de Rock Ridge, pas El Torito, fichier < 4 Gio |
| Volumes `.001` | ✅ découpe + lecture | ✅ | ✅ | ✅ | ❌ | — | tests |

Oracle d'interopérabilité : 7-Zip 7z.exe uniquement. Pas de test avec WinRAR/Keka/Archive Utility/p7zip Linux/unzip.
