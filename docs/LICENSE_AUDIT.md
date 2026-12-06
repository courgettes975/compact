# Audit des licences — RLE Archive (Phase 01)

Date : 2026-12-06. Auteur : agent A15 (licences).
Ce document est une analyse technique de conformité, **pas un avis juridique**. Toute décision de distribution commerciale doit être validée par un juriste.

Légende : **[V]** vérifié à la source citée le 2026-12-06 ; **[I]** incertitude ou interprétation. Détails et liens par projet : `docs/GITHUB_RESEARCH.md`.

## 1. Principes retenus

1. Aucun code tiers n'est copié dans le dépôt : uniquement des dépendances déclarées (Cargo/npm) ou des binaires externes, chacun avec sa notice.
2. Aucune archive utilisateur n'est modifiée à l'origine (règle projet).
3. RAR : **lecture/extraction seulement**. Aucune création de RAR, aucune réimplémentation de l'algorithme de compression RAR.
4. Chaque dépendance ajoutée doit passer un contrôle de licence automatisé (voir section 7).

## 2. Inventaire des licences candidates

| Composant | Licence [V] | Copyleft | Impact distribution binaire |
| --- | --- | --- | --- |
| crate `zip` 9.9.0 | MIT | Non | Notice de copyright à fournir. |
| crate `sevenz-rust2` 0.27.0 | Apache-2.0 | Non | Texte de licence + NOTICE éventuel. |
| crate `tar` 0.4.46 | MIT OR Apache-2.0 | Non | Choisir MIT ou Apache-2.0, fournir la notice. |
| crate `flate2` 1.1.11 | MIT OR Apache-2.0 | Non | Idem ; backend `miniz_oxide` : MIT OR Zlib OR Apache-2.0. |
| crates `xz2` 0.1.7, `liblzma` 0.4.9 | MIT(/Apache-2.0) | Non | Lient liblzma (xz-utils) en C : licence à vérifier lors du packaging (domaine public / 0BSD selon les fichiers) [I]. |
| crate `lzma-rs` 0.3.0 | MIT | Non | Notice. |
| crate `zstd` 0.14.5 / `zstd-sys` | BSD-3-Clause / BSD-3-Clause AND BSD-2-Clause | Non | Reproduire copyright et avertissement ; pas d'endossement. |
| crate `bzip2` 0.6.1 | MIT OR Apache-2.0 | Non | `libbz2-rs-sys` : licence `bzip2-1.0.6` (BSD-like) [V sur le champ crates.io]. |
| crates `aes`, `cbc`, `ctr`, `aes-gcm`, `pbkdf2`, `hmac`, `sha1` | MIT OR Apache-2.0 (aes-gcm : Apache-2.0 OR MIT) | Non | Notices. |
| crate `unrar` 0.5.8 (wrapper) | MIT OR Apache-2.0 | Non pour le wrapper | **Contient le code UnRAR : voir section 3.** |
| crate `rar` 0.4.0 | MIT | Non | Pur Rust ; ne contient pas le code UnRAR d'après sa description, non vérifié dans les sources [I]. |
| crate `compress-tools` 0.16.1 | MIT OR Apache-2.0 | Non | Lie libarchive. |
| libarchive 3.8.11 | BSD-2-Clause majoritaire, exceptions par fichier | Non | Reproduire les notices de `COPYING` ; vérifier les fichiers sous autres licences (BSD-3, CC0/OpenSSL/Apache-2.0). |
| 7-Zip 26.06 (binaire/lib) | LGPL-2.1-or-later + restriction unRAR sur `Rar*` ; BSD-3 (Lzfse, ZstdDec) ; BSD-2 (Xxh64) | LGPL (faible) | Voir section 4. |
| PeaZip, NanaZip, Keka, SharpCompress | LGPL-3.0 / MIT (+ 7-Zip) / inconnue / MIT | Variable | Références seulement : aucun code repris. |
| LZMA SDK | Domaine public (selon 7-zip.org) | Non | Aucune obligation, mais vérifier le contenu exact avant usage [I]. |

Ces données de licence proviennent des API crates.io et GitHub et des fichiers de licence des dépôts ; les arbres de dépendances transitives n'ont **pas** encore été audités (aucun `Cargo.lock` examiné) [I].

## 3. UnRAR : restriction détaillée

### 3.1 Textes vérifiés

Deux formulations existent et doivent être distinguées [V] :

**A. Licence UnRAR du paquet RARLAB** (`license.txt` vendorisé dans `unrar_sys`, UnRAR 7.1.0 daté 12/05/2024) :
- Tous les droits sur RAR et UnRAR appartiennent à Alexander Roshal.
- Le code source UnRAR peut être utilisé dans tout logiciel pour traiter des archives RAR, **gratuitement**, mais **ne peut pas être utilisé pour développer un archiveur compatible RAR (WinRAR) ni pour recréer l'algorithme de compression RAR, qui est propriétaire**.
- La distribution du code UnRAR **modifié**, séparément ou dans un autre logiciel, est permise **à condition que le texte complet du paragraphe 2 (à partir de « UnRAR source code ») soit inclus dans la licence, ou dans la documentation si aucune licence n'est disponible, et dans les commentaires de code source du paquet résultant**.
- L'utilitaire UnRAR peut être distribué librement, y compris à l'intérieur d'autres logiciels ; l'installation/utilisation vaut acceptation des termes ; en cas de désaccord, supprimer les fichiers et cesser l'usage.
- Aucune garantie ; aucune responsabilité de l'auteur pour perte de données.

**B. Restriction « unRAR license restriction » telle que reprise par 7-Zip** (`DOC/License.txt`, 7-Zip 26.06) :
- Le moteur de décompression RAR de 7-Zip a été développé à partir du code unRAR ; copyrights d'origine à Alexander Roshal.
- Les sources unRAR ne peuvent pas servir à recréer l'algorithme de compression RAR ; la distribution de sources unRAR modifiées, séparément ou dans un autre logiciel, est permise si la documentation et les commentaires de code précisent clairement que le code ne peut pas servir à développer un archiveur compatible RAR (WinRAR).
- Pour les fichiers `Rar*`, il faut respecter **à la fois** la LGPL et cette restriction.

### 3.2 Ce que cela implique pour RLE Archive

1. **Interdiction de recréer l'algorithme RAR.** Le projet ne doit ni implémenter ni exposer la **compression** RAR, ni utiliser le code UnRAR comme base d'un compresseur compatible RAR. Pas de bouton, de commande CLI ni de format de sortie « RAR » en création. (Fait : exigence de licence [V].)
2. **Redistribution du code source UnRAR.** Si la build intègre le code UnRAR (cas de `unrar_sys`, qui compile les sources C++ vendorisées [V]) :
   - le code source vendorisé doit rester accompagné de son `license.txt` d'origine ;
   - si le code est **modifié** (le dépôt `unrar.rs` applique des patchs listés dans `patches.txt` [V]) et redistribué, le paragraphe 2 doit apparaître intégralement dans la licence ou la documentation du paquet et dans les commentaires de code source du paquet résultant [V, texte A] ;
   - la notice du produit doit mentionner que le code UnRAR ne peut pas servir à développer un archiveur compatible RAR.
3. **Redistribution du binaire.** Le texte A (7.1.0) autorise la distribution de l'utilitaire, y compris à l'intérieur d'autres logiciels [V]. Une variante plus ancienne du texte, fournie dans `DOC/unRarLicense.txt` du dépôt 7-Zip, ajoute qu'aucune personne ni société ne peut facturer la distribution d'UnRAR sans autorisation écrite du titulaire [V] ; cette clause n'apparaît pas dans le texte 7.1.0. Conclusion prudente : ne pas vendre UnRAR séparément ; son inclusion dans l'application est permise.
4. **Pas de relicenciement.** Le code UnRAR n'est ni MIT/Apache ni LGPL : le wrapper `unrar` est MIT OR Apache-2.0 [V], mais l'artefact lié contient un code sous licence UnRAR. Le SPDX du produit doit donc refléter cela (voir 3.3).
5. **Compatibilité avec une licence libre.** Cette licence n'est pas une licence open source au sens OSI/FSF (usage restreint par un champ d'application) ; la compatibilité avec un code GPL du projet est donc discutable [I, interprétation courante, non juridique]. À valider si RLE Archive choisit GPL/LGPL.
6. **Applicabilité de la restriction à d'autres moteurs.** La restriction concerne le code UnRAR et ses dérivés (7-Zip `Rar*`). Une implémentation indépendante (crate `rar`, libarchive) n'en dépend pas *a priori*, mais l'indépendance de leur développement vis-à-vis du code UnRAR n'a pas été vérifiée [I].

### 3.3 Représentation SPDX suggérée

Le texte de licence UnRAR n'a pas, à notre connaissance, d'identifiant SPDX officiel [I]. Suggestion : `LicenseRef-UnRAR` (fichier `LICENSES/LicenseRef-UnRAR.txt` contenant `license.txt` d'origine) pour le composant, et `MIT OR Apache-2.0` pour le wrapper.

### 3.4 Options d'intégration RAR (lecture), du moins au plus contraignant

| Option | Avantage | Contrainte de licence |
| --- | --- | --- |
| libarchive (FFI) | Licence BSD-2 ; lit RAR/RAR5 avec « limitations » [V, README] | Notice BSD ; compatibilité chiffrement/volumes à tester. |
| crate `rar` (pur Rust, MIT) | Aucun code UnRAR (à confirmer) | Maturité faible (11 445 téléchargements) [V] ; fiabilité inconnue [I]. |
| crate `unrar` (code RARLAB statique) | Référence de compatibilité | Respect section 3.2 (notice, texte intégral si modifié, pas de compression RAR). |
| 7-Zip externe (`7zz`) | Isolation par processus | LGPL + restriction unRAR si redistribué ; fournir sources/offre selon LGPL. |
| UnRAR externe (binaire RARLAB) | Aucun code UnRAR dans l'app | Libre distribution du binaire autorisée (texte A) ; ne pas modifier ni facturer séparément. |

**Recommandation provisoire (à valider par A01/A07)** : lecture RAR via un moteur isolé et facultatif (module optionnel), documenter la restriction dans l'UI « À propos » et le fichier NOTICE, ne jamais compiler de chemin de création RAR.

## 4. LGPL (7-Zip, éventuel)

- 7-Zip est sous LGPL-2.1-or-later [V]. Si 7-Zip est utilisé **comme programme séparé**, les obligations se limitent à la notice et à la mise à disposition du texte de licence et des sources correspondantes (ou d'une offre écrite) [I, interprétation standard de la LGPL].
- Une liaison statique dans le binaire RLE Archive imposerait de permettre le relink ; **à éviter** pour garder le produit permissif.
- Les fichiers Zstd/Lzfse/Xxh64 de 7-Zip sont en BSD ; ils ne dispensent pas de respecter la LGPL pour le reste.
- La licence de 7-Zip contient aussi la mention des droits d'Igor Pavlov (« 1999-2026 ») : à reproduire dans les notices [V].

## 5. Obligations de notice à produire (liste de travail pour A13/A12)

1. `THIRD_PARTY_NOTICES.md` : nom, version, licence SPDX, copyright, URL source de chaque dépendance livrée (générée par `cargo about` ou `cargo deny` — outil à valider, non exécuté ici [I]).
2. Copie des textes : MIT, Apache-2.0, BSD-2, BSD-3, et si présents LGPL-2.1, UnRAR.
3. NOTICE Apache-2.0 des composants qui en fournissent (à contrôler crate par crate) [I].
4. Mention « UnRAR » si le code est embarqué (section 3.2).
5. Installateurs et version portable : inclure les mêmes notices (les deux formes sont des distributions).
6. Page « À propos / Licences » de l'application (A10).

## 6. Risques et lacunes de cet audit

| Réf. | Risque | Niveau | État |
| --- | --- | --- | --- |
| R1 | Intégration UnRAR sans le texte intégral de la licence dans documentation et commentaires | Élevé | Prévenir par la notice (section 3.2). |
| R2 | Introduction involontaire d'une fonction de création RAR | Élevé | Interdire par revue de code et test d'interface. |
| R3 | Dépendances transitives non auditées | Moyen | À faire dès que `Cargo.lock` existe. |
| R4 | Licence de Keka et contenu de PeaZip non vérifiés | Faible (références seulement) | Ne rien réutiliser. |
| R5 | Indépendance du code `rar` et libarchive vis-à-vis d'UnRAR non vérifiée | Moyen | À contrôler avant de s'en prévaloir. |
| R6 | Licence du projet RLE Archive non encore décidée | Moyen | Décision en Phase 02 ; conditionne GPL vs permissive. |
| R7 | Marques : « RAR » et « WinRAR » appartiennent à RARLAB/win.rar GmbH [I] | Faible | Utiliser le nom du format sans suggérer d'affiliation. |
| R8 | Brevets sur algorithmes (ex. AES, LZMA) | Faible | Non évalué [I]. |

## 7. Contrôles recommandés (non exécutés)

- `cargo deny check licenses` avec liste blanche : MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib, 0BSD, bzip2-1.0.6, Unicode-3.0, plus exception nommée pour UnRAR.
- Vérification CI (A12) que le fichier `THIRD_PARTY_NOTICES.md` est à jour et que le binaire n'exporte aucune fonction de compression RAR.
- Relecture juridique avant première release publique.

## 8. Limites

- Analyse faite sur métadonnées et fichiers de licence lus en ligne ; aucun paquet n'a été téléchargé ni compilé ; aucune archive existante n'a été touchée.
- Les versions et dates peuvent évoluer ; revérifier avant chaque release.
- Ne constitue pas un avis juridique.

## 9. Sources principales

- Licence 7-Zip : https://github.com/ip7z/7zip/blob/main/DOC/License.txt
- Licence UnRAR vendorisée (UnRAR 7.1.0) : https://github.com/muja/unrar.rs/blob/master/unrar_sys/vendor/unrar/license.txt
- Source UnRAR officielle : https://www.rarlab.com/rar_add.htm
- Crate `unrar` : https://github.com/muja/unrar.rs
- libarchive : https://github.com/libarchive/libarchive/blob/master/COPYING
- NanaZip : https://github.com/M2Team/NanaZip/blob/main/License.md
- PeaZip : https://github.com/peazip/PeaZip
- LZMA SDK : https://www.7-zip.org/sdk.html
- crates.io (champs `license`) : https://crates.io/
