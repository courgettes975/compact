# Recherche GitHub / écosystème — RLE Archive (Phase 01)

Date de la recherche : 2026-12-06. Auteur : agent A15 (licences).
Aucun code n'a été copié ni téléchargé dans le projet. Les métadonnées proviennent de l'API GitHub (`gh api`), de l'API crates.io et des pages officielles citées.

## Légende

- **[V]** = fait vérifié le 2026-12-06 à la source citée.
- **[I]** = incertitude / non vérifié / déduction. À confirmer avant décision.
- Étoiles et dates `pushed_at` sont un instantané du 2026-12-06 (elles changent). `pushed_at` = dernier push toutes branches, pas dernière release.
- « SPDX GitHub » = champ `license` renvoyé par l'API GitHub (détection automatique, parfois `NOASSERTION`). Il ne remplace pas la lecture du fichier de licence.

## 1. Synthèse

| Projet | Langage | Licence (SPDX / texte) | Dernier push [V] | Étoiles [V] | Réutilisation pour RLE Archive |
| --- | --- | --- | --- | --- | --- |
| 7-Zip (ip7z/7zip) | C/C++ | LGPL-2.1-or-later + restriction unRAR sur `Rar*` ; BSD-3 (Lzfse, ZstdDec), BSD-2 (Xxh64) | 2026-11-07 | 4713 | Référence de comportement ; binaire externe ou lib dynamique possible (LGPL). Ne pas recopier de code. |
| p7zip (p7zip-project) | C/C++ | Texte de 7-Zip 2020 : LGPL + restriction unRAR | 2025-05-20 | 966 | Portage Unix ; privilégier 7-Zip officiel (7zz) sur Linux/macOS. |
| NanaZip | C++ | MIT pour son code propre, hors 7-Zip et tiers (GitHub : NOASSERTION) | 2026-12-01 | 16579 | Référence UX Windows ; à ne pas intégrer (dérive de 7-Zip, packaging MSIX). |
| PeaZip | Pascal (Lazarus) | LGPL-3.0 | 2026-12-05 | 8242 | Référence fonctionnelle ; frontal sur 7z/unrar externes. Pas de réutilisation de code. |
| Keka | non applicable | Non vérifiée [I] | 2026-11-09 | 7756 | Référence UX macOS uniquement. |
| libarchive | C | BSD-2-Clause majoritaire, fichiers mixtes (GitHub : NOASSERTION) | 2026-12-06 | 3684 | Candidat lecture multi-formats (dont RAR/RAR5 en lecture) via FFI. |
| 7-Zip SDK / LZMA SDK | C/C++/C#/Java | Domaine public (LZMA SDK) | release 26.06 du 2026-11-06 | n/a | Référence pour LZMA/7z ; non indispensable côté Rust. |
| lib7zip (stonewell / itchio) | C++ | MPL-2.0 | 2023-01-28 / 2026-02-01 | 139 / 13 | Peu pertinent (wrapper de 7z.dll). |
| SharpCompress | C# | MIT | 2026-12-06 | 2600 | Hors stack (Rust/TS). Référence de formats uniquement. |
| zip (zip-rs/zip2) | Rust | MIT | 2026-12-05 | 393 | Candidat principal ZIP. |
| sevenz-rust2 | Rust | Apache-2.0 | 2026-11-28 | 132 | Candidat principal 7z. |
| tar | Rust | MIT OR Apache-2.0 | 2026-12-01 | 749 | Candidat TAR. |
| flate2 | Rust | MIT OR Apache-2.0 | 2026-11-21 | 1136 | Candidat gzip/deflate. |
| xz2 | Rust | MIT/Apache-2.0 | 2024-02-26 | 93 | Peu actif ; voir `liblzma`. |
| lzma-rs | Rust | MIT | 2024-07-17 | 151 | Peu actif, pur Rust, perf limitée [I]. |
| zstd (zstd-rs) | Rust | BSD-3-Clause (zstd-sys : BSD-3 AND BSD-2) | 2026-11-30 | 673 | Candidat zstd. |
| bzip2 (bzip2-rs) | Rust/C | MIT OR Apache-2.0 | 2026-02-09 | 174 | Candidat bzip2. |
| aes (RustCrypto) | Rust | MIT OR Apache-2.0 | 2026-11-24 | 788 | Candidat chiffrement (primitive uniquement). |
| unrar (crate) | Rust + C++ vendorisé | Wrapper MIT OR Apache-2.0 ; code C++ sous licence UnRAR | 2025-04-14 | 127 | Lecture RAR seule ; contraintes de licence (voir `LICENSE_AUDIT.md`). |
| compress-tools | Rust | MIT OR Apache-2.0 (dépend de libarchive) | 2026-11-30 | 88 | Binding libarchive ; moins de contrôle que FFI direct. |

## 2. Fiches détaillées

### 2.1 7-Zip (ip7z/7zip) — https://github.com/ip7z/7zip
- Langage : C/C++ [V]. Licence : `DOC/License.txt` [V] : LGPL pour tous les fichiers sans mention contraire ; fichiers `CPP/7zip/Compress/Rar*` sous « GNU LGPL with unRAR license restriction » ; `LzfseDecoder.cpp` et `C/ZstdDec.c` en BSD-3-Clause ; `C/Xxh64.c` en BSD-2-Clause ; certains fichiers en domaine public. Le champ SPDX GitHub est vide (aucune détection) [V].
- Activité : dernière release 26.06 publiée le 2026-11-07 ; push du 2026-11-07 [V].
- Formats : 7z, ZIP, TAR, GZ, BZ2, XZ, RAR (extraction), etc. La liste exhaustive n'a pas été vérifiée ici [I].
- Risques : la restriction unRAR s'applique à tout code dérivé des fichiers `Rar*` ; la notice doit citer le texte (voir `LICENSE_AUDIT.md`). LGPL : obligations de liaison/relink si lien statique.
- Réutilisation : utilisation comme programme externe (`7zz`/`7z`) ou comme banc de référence pour tests de compatibilité. Pas de copie de code.
- Sources : https://github.com/ip7z/7zip/blob/main/DOC/License.txt

### 2.2 p7zip — https://github.com/p7zip-project/p7zip
- Description GitHub : « A new p7zip fork with additional codecs and improvements » [V]. Dernière release listée : v17.05 (2023-02-20) ; dernier push 2025-05-20 [V].
- Licence : `License.txt` reprend le texte de 7-Zip 2020 (LGPL + restriction unRAR, Lzfse en BSD-3) [V]. SPDX GitHub : NOASSERTION [V].
- Risques : fork communautaire ; le projet p7zip historique (SourceForge) est réputé abandonné, mais cela n'a pas été revérifié [I]. 7-Zip officiel fournit désormais des builds Linux/macOS (annoncés sur la page SDK : « macOS et Linux support » depuis 21.02) [V].
- Réutilisation : non recommandée comme dépendance ; préférer 7-Zip officiel.

### 2.3 NanaZip — https://github.com/M2Team/NanaZip
- Langage : C++ [V]. Licence : `License.md` : le code propre (hors 7-Zip, dérivés de 7-Zip et bibliothèques tierces) est sous MIT ; le logo et les icônes ont un régime d'autorisation séparé [V]. Le champ SPDX GitHub vaut NOASSERTION [V].
- Activité : release 7.0.1882.0 du 2026-10-26 ; push du 2026-12-01 [V].
- Risques : le code dérivé de 7-Zip reste sous les licences de 7-Zip (LGPL + unRAR). Les actifs graphiques ne sont pas réutilisables sans lire leur autorisation.
- Réutilisation : inspiration d'intégration shell Windows ; pas de reprise de code.

### 2.4 PeaZip — https://github.com/peazip/PeaZip
- Langage : Pascal/Lazarus [V]. Licence : LGPL-3.0 (SPDX GitHub) ; le README indique « LGPLv3 » [V].
- Activité : release 11.5.0 du 2026-12-05 [V].
- README : indique l'usage de technologies de 7-Zip/p7zip, FreeArc, PAQ/ZPAQ, PEA, UPX, Brotli, Zstd [V]. Les binaires externes embarqués et leurs licences individuelles n'ont pas été audités [I].
- Réutilisation : référence fonctionnelle ; code Pascal non réutilisable dans la stack Rust/TS.

### 2.5 Keka — https://github.com/aonez/Keka
- Le dépôt contient principalement `README.md`, `Wiki`, `Translations*`, `Img`, `Bin`, `tests` : il sert au suivi d'incidents et au wiki, d'après son README [V]. Aucun fichier de licence détecté (SPDX absent, `/license` renvoie 404) [V].
- Dernière release listée : v1.6.8 (2026-09-24) [V].
- Licence de l'application et disponibilité du code source : non vérifiées. La page https://www.keka.io n'a pas pu être lue par l'outil de lecture web [I].
- Réutilisation : aucune ; référence UX macOS seulement.

### 2.6 libarchive — https://github.com/libarchive/libarchive
- Langage : C [V]. Licence : `COPYING` : code sous BSD-2-Clause en règle générale, avec exceptions (fichiers UC Regents BSD-3, domaine public, fichiers blake2 triple licence CC0/OpenSSL/Apache-2.0, etc.) ; les en-têtes de fichiers font foi [V]. SPDX GitHub : NOASSERTION [V].
- Activité : release 3.8.11 du 2026-10-30 ; push du 2026-12-06 [V].
- Formats lus (README) : ZIP/ZIPX (bzip2, zstd, ppmd8, lzma, xz), 7-Zip (dont zstd), RAR et RAR 5.0 « avec certaines limitations dues au statut propriétaire de RAR » [V]. L'écriture RAR n'est pas supportée [V par absence dans la liste, non confirmé explicitement] [I].
- Le fichier `archive_read_support_format_rar5.c` porte un en-tête BSD-2-Clause (Grzegorz Antoniak, 2018) [V]. La mention éventuelle d'une implémentation indépendante du code unRAR n'a pas été trouvée dans la partie lue (1000 premières lignes sur 4792) [I].
- Risques : dépendance native (FFI, packaging multi-OS) ; surface d'attaque C (historique de CVE non audité ici [I]).
- Réutilisation : option pour lecture multi-formats par FFI ; compatible avec une redistribution sous licence permissive.

### 2.7 7-Zip SDK / LZMA SDK — https://www.7-zip.org/sdk.html
- Version 26.06 datée du 2026-11-06 [V]. La page indique que le LZMA SDK est placé dans le domaine public depuis la version 4.62 [V].
- Le SDK fournit du C/C++/C#/Java pour LZMA/LZMA2, 7z « réduit » et XZ [V]. Le contenu précis du paquet (fichiers sous une autre licence) n'a pas été inspecté : l'archive n'a pas été téléchargée [I].
- Réutilisation : spécification de référence ; la stack Rust dispose d'implémentations dédiées (voir 2.10, 2.12).

### 2.8 lib7zip
- stonewell/lib7zip : C++, MPL-2.0, 139 étoiles, dernier push 2023-01-28 [V]. itchio/lib7zip : fork, MPL-2.0, 13 étoiles, push 2026-02-01 [V]. itchio/libc7zip : wrapper C, MIT, push 2026-09-14 [V] ; son README (via recherche web) signale du code de conversion UTF en LGPL-2.1 issu de 7-Zip [I, information secondaire].
- Alternative active : rikyoz/bit7z, MPL-2.0, 859 étoiles, push 2026-11-24 [V].
- Réutilisation : peu utile (ces bibliothèques chargent `7z.dll`/`7z.so`).

### 2.9 SharpCompress — https://github.com/adamhathcock/sharpcompress
- C#, MIT [V], release 0.50.12 du 2026-11-25, push 2026-12-06, 2600 étoiles [V].
- Formats annoncés : lecture RAR, 7z, ZIP, TAR, BZip2, GZip, LZip, XZ, Zstd, ARC, ARJ, ACE, LZW ; écriture ZIP, TAR, BZip2, GZip, LZip, Zstandard, 7zip [V, README]. Le README recommande de ne pas utiliser RAR (format propriétaire) [V].
- Hors stack : utile uniquement comme référence de matrice de formats.

### 2.10 Crate `zip` (zip-rs/zip2) — https://github.com/zip-rs/zip2
- Rust, MIT, v9.9.0 du 2026-11-28 ; 393 étoiles [V]. Dépôt de la crate `zip` d'après crates.io [V].
- Compression : Deflate, Deflate64 (lecture), Bzip2, LZMA (lecture), XZ, PPMd, Zstd (non revérifié [I]), chiffrement AES (AE-1/AE-2) ; ZipCrypto : non revérifié [I]. Certains codecs sont en lecture seule (README) [V].
- Risques : surface de zip-slip côté appelant (validation des chemins à la charge de RLE Archive) ; dépendances optionnelles par features.
- Réutilisation : dépendance directe recommandée (A02/A07).

### 2.11 Crate `sevenz-rust2` — https://github.com/hasenbanck/sevenz-rust2
- Rust, Apache-2.0, v0.27.0 (2026-11-26), 132 étoiles [V]. Successeur de `sevenz-rust` (dernière MAJ 2024-07-17) [V pour les dates ; le lien de filiation est une déduction [I]].
- Codecs : COPY, LZMA, LZMA2, BZIP2, PPMD, ZSTD et BROTLI (marqués « * » = features), AES ; compression et décompression [V, README].
- Risques : projet jeune, peu d'étoiles ; volumes multiples et archives réparées/endommagées non évalués [I].

### 2.12 Autres crates Rust (données crates.io, 2026-12-06)

| Crate | Version | Licence [V] | Dernière MAJ crates.io [V] | Remarque |
| --- | --- | --- | --- | --- |
| tar | 0.4.46 | MIT OR Apache-2.0 | 2026-05-18 | Dépôt aujourd'hui sous composefs/tar-rs (redirection GitHub) [V]. |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | 2026-11-06 | Backends : miniz_oxide (MIT OR Zlib OR Apache-2.0) par défaut, zlib optionnel [I]. |
| xz2 | 0.1.7 | MIT/Apache-2.0 | 2022-06-06 | Lie liblzma en C ; crate peu active. |
| liblzma | 0.4.9 | MIT OR Apache-2.0 | 2026-10-19 | Alternative active à xz2 (rôle de successeur non confirmé [I]). |
| lzma-rs | 0.3.0 | MIT | 2023-01-04 | Pur Rust, inactif. |
| zstd | 0.14.5 | BSD-3-Clause | 2026-11-24 | `zstd-sys` : BSD-3-Clause AND BSD-2-Clause. |
| bzip2 | 0.6.1 | MIT OR Apache-2.0 | 2025-10-16 | Dépend de `libbz2-rs-sys` (licence `bzip2-1.0.6`) ou libbz2 C selon features [I]. |
| aes | 0.9.4 | MIT OR Apache-2.0 | 2026-11-02 | Primitive AES seule ; le mode (CBC `cbc`, CTR `ctr`, GCM `aes-gcm`), la dérivation (`pbkdf2`, `hmac`, `sha1`) sont des crates distinctes, toutes MIT OR Apache-2.0 [V]. Aucun audit cryptographique tiers vérifié [I]. |
| unrar | 0.5.8 | MIT OR Apache-2.0 (wrapper) | 2025-02-19 | Voir 2.13. |
| compress-tools | 0.16.1 | MIT OR Apache-2.0 | 2026-04-23 | Nécessite libarchive ≥ 3.2.0 installée ; options de lien statique [V, README]. |
| rar | 0.4.0 | MIT | 2025-11-05 | Extracteur RAR « natif » basé sur nom (https://github.com/Roba1993/RAR) ; 11 445 téléchargements seulement ; maturité et couverture RAR5 non évaluées [I]. |

### 2.13 UnRAR (RARLAB) et crates associées
- Source officielle : https://www.rarlab.com/rar_add.htm (rubrique « UnRAR source »), texte de licence dans `license.txt` du paquet [V].
- Crate `unrar` / `unrar_sys` : dépôt https://github.com/muja/unrar.rs, Apache-2.0 (GitHub), 127 étoiles, dernier push 2025-04-14 [V]. Le README précise : wrapper haut niveau sur la bibliothèque C++ de RARLAB, liaison statique, compilation depuis les sources ; le code C++ embarqué utilise sa propre licence (fichier `unrar_sys/vendor/unrar/license.txt`) [V]. Version UnRAR vendorisée : 7.1.0 (version.hpp, 12/05/2024) [V].
- Le détail de la restriction est dans `docs/LICENSE_AUDIT.md`, section UnRAR.
- Crate `rar` (pur Rust) : voir tableau 2.12.

## 3. Conclusions de recherche (pour A01/A02/A07)

1. Piles Rust permissives (MIT / Apache-2.0 / BSD) disponibles et actives pour ZIP, 7z, TAR, gzip, zstd, bzip2 [V].
2. Seul point juridiquement sensible : RAR. Les options de lecture sont : (a) `unrar` (wrapper permissif + code RARLAB sous licence propre), (b) libarchive (BSD) avec limitations, (c) crate `rar` pur Rust (maturité inconnue), (d) 7-Zip externe (LGPL + restriction unRAR).
3. Aucune de ces sources ne permet de **créer** des RAR : la création RAR est donc exclue du périmètre.
4. Points à vérifier en Phase 02 : couverture RAR5/chiffrement par chaque option, volumes multiples, comportement sur archives corrompues, empreinte binaire, support Windows ARM64.

## 4. Limites de cette recherche

- Pas de clonage ni de compilation des projets : les affirmations de formats viennent des README et pages officielles, pas de tests exécutés.
- Les étoiles et dates sont celles de l'API GitHub le 2026-12-06 ; elles peuvent varier.
- Keka, lib7zip (README d'origine), contenu complet du LZMA SDK, et historique de CVE n'ont pas été vérifiés en profondeur.
- Aucun avis juridique : voir les réserves de `docs/LICENSE_AUDIT.md`.

## 5. Sources

- https://github.com/ip7z/7zip — https://github.com/ip7z/7zip/blob/main/DOC/License.txt
- https://github.com/p7zip-project/p7zip
- https://github.com/M2Team/NanaZip — https://github.com/M2Team/NanaZip/blob/main/License.md
- https://github.com/peazip/PeaZip — https://github.com/aonez/Keka — https://www.keka.io
- https://github.com/libarchive/libarchive — https://github.com/libarchive/libarchive/blob/master/COPYING
- https://www.7-zip.org/sdk.html
- https://github.com/stonewell/lib7zip — https://github.com/itchio/lib7zip — https://github.com/itchio/libc7zip — https://github.com/rikyoz/bit7z
- https://github.com/adamhathcock/sharpcompress
- https://github.com/zip-rs/zip2 — https://github.com/hasenbanck/sevenz-rust2 — https://github.com/composefs/tar-rs — https://github.com/rust-lang/flate2-rs — https://github.com/alexcrichton/xz2-rs — https://github.com/gendx/lzma-rs — https://github.com/gyscos/zstd-rs — https://github.com/trifectatechfoundation/bzip2-rs — https://github.com/RustCrypto/block-ciphers — https://github.com/OSSystems/compress-tools-rs
- https://github.com/muja/unrar.rs — https://www.rarlab.com/rar_add.htm — https://github.com/Roba1993/RAR
- https://crates.io/ (API consultée pour les licences et dates de chaque crate)
