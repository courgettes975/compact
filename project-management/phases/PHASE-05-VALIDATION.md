# PHASE-05 — Validation (2026-12-06)

Statut : EN VALIDATION — réparation 7z, volumes .001, ajout/suppression livrés ; limites ci-dessous.

## Réalisé et mesuré
- **Récupération/réparation 7z** (`sevenz::repair`) : lecture séquentielle, puis re-tentative fichier par fichier après une erreur ; seuls les fichiers au CRC vérifié sont écrits dans une NOUVELLE archive, qui est rouverte et décodée. En-tête illisible → `Unrecoverable`, aucun fichier créé. Original jamais modifié, destination jamais écrasée.
- **Volumes bruts `.001/.002…`** (`volumes`) : assemblage dans un fichier temporaire (list/test/extract/diagnose/repair acceptent un `.001`), volume manquant détecté (nom du volume cité), découpage `rle split --size 100m` sans écrasement.
- **Façade `ops` partagée** : la CLI est réécrite par-dessus (dette de la Phase 04 réglée) ; GUI et CLI utilisent le même chemin de code.
- Tests Rust : **31/31**, clippy `-D warnings` propre (dont découpage→assemblage identique, volume manquant, 7z corrompu au milieu → fichiers sains récupérés et identiques, garbage → rien créé).
- **Matrice (hors RAR)** : moteur **45 PASS / 10 NOT RUN / 0 FAIL** (avant : 38/17/0). Nouveaux PASS mesurés : ZIP-011, ZIP-012, 7Z-011, 7Z-012, 7Z-017, 7Z-018, 7Z-019. pytest 55/55.

- **Ajout / suppression** (`modify`, CLI `rle modify --add --remove`, GUI : « Ajouter à l'archive », « Supprimer » par ligne) : reconstruction par extraction sûre → modification → NOUVELLE archive du même format (zip, 7z, tar, tar.gz, tar.xz) → test ; refus si destination existante, doublon, élément absent, chemin `..`, entrées refusées à l'extraction, archive vide. Original octet pour octet inchangé (testé). Mesuré : 7-Zip déclare « Everything is Ok » sur les sorties zip, 7z, tar.gz. Tests Rust 33/33, UI 24/24.
le modify --add --remove, GUI : « Ajouter à l'archive », « Supprimer » par ligne) : reconstruction par extraction sûre → modification → NOUVELLE archive du même format (zip, 7z, tar, tar.gz, tar.xz) → test ; refus si destination existante, doublon, élément absent, chemin `..`, entrées refusées à l'extraction, archive vide. Original octet pour octet inchangé (testé). Mesuré : 7-Zip déclare « Everything is Ok » sur les sorties zip, 7z, tar.gz. Tests Rust 33/33, UI 24/24.
- **GUI** : découpage en volumes (Mio par volume) ajouté.

## NOT RUN restants (non implémentés)
Chiffrement ZIP/7z (ZIP-009/010, 7Z-008/009) → Phase 06 ; SEC-008/009/010/012/013/014 (secrets, annulation, disque plein, temporaires, interruption, concurrence).

## Non fait (ne pas déclarer fait)
- Ajout/suppression = reconstruction : paramètres de compression, dates et droits ne sont pas conservés ; espace disque temporaire ≈ contenu décompressé ; flux simples GZIP/XZ non modifiables.
- **ZIP segmenté natif** (`.z01`, `.zip`) et RAR multivolume : non gérés ; seules les coupures brutes `.001` (format 7-Zip) le sont.
- Réparation 7z avec **en-tête corrompu** (ex. 7Z-001..007 si présents) : non récupérable ici ; pas de recherche de signatures de blocs.
- Dans un bloc **solide**, tout ce qui suit le point de corruption est perdu ; au plus 500 fichiers retentés un par un après une erreur ; fichier > 512 Mio non récupéré individuellement.
- Assemblage des volumes = copie temporaire (espace disque ≈ taille de l'archive) ; le volume final manquant n'est détecté que par l'échec de lecture de l'archive tronquée.
- GUI : boutons ajouter/supprimer/découper testés avec backend simulé seulement ; ouverture d'un `.001` et dialogues natifs non testés à la main.
- Mesuré avec 7-Zip comme seul oracle/générateur de volumes.

