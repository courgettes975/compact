# Matrice des scénarios — exécution réelle

Oracle : 7-Zip (`7z.exe`). Colonne Fixture/Oracle = mesurée. Colonne Moteur RLE = BLOCKED (moteur inexistant).
RAR-001..020 : N/A (hors périmètre, décision utilisateur).

| ID | Scénario | Fixture/Oracle | Moteur RLE | Détail |
|---|---|---|---|---|
| ZIP-001 | ZIP sain | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| ZIP-002 | Répertoire central supprimé | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-003 | Répertoire central corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-004 | Archive tronquée | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-005 | CRC incorrect | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-006 | Fichier corrompu parmi dix | PASS | BLOCKED | 7z t rc=2 (erreur attendue); fichiers intacts extraits 9 (min 9) |
| ZIP-007 | ZIP64 sain (champs ZIP64 locaux forcés) | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| ZIP-008 | ZIP64 corrompu (données ; EOCD64 non couvert) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-009 | ZIP chiffré AES-256 | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| ZIP-010 | Mot de passe incorrect | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-011 | Multivolume complet | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| ZIP-012 | Volume manquant | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-013 | Fichier vide | PASS | BLOCKED | 7z t rc=0; hashes ok 2/2 |
| ZIP-014 | Noms Unicode | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| ZIP-015 | Traversée de répertoires (fixture hostile) | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| ZIP-016 | Zip bomb (64 Mo de zéros) | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| ZIP-017 | En-tête local corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-018 | Entrées dupliquées | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| ZIP-019 | Archive reconstruite (fixture : répertoire central supprimé) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| ZIP-020 | Réparation impossible (données aléatoires) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-001 | Archive saine | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| 7Z-002 | En-tête initial corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-003 | En-tête suivant corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-004 | CRC incorrect (solide, bloc de données) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-005 | Non solide corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-006 | Solide corrompu | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-007 | Archive tronquée | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-008 | Archive chiffrée (AES-256) | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| 7Z-009 | Mot de passe incorrect | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-010 | En-tête chiffré endommagé | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-011 | Multivolume complet | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| 7Z-012 | Volume manquant | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-013 | Fichier vide | PASS | BLOCKED | 7z t rc=0; hashes ok 2/2 |
| 7Z-014 | Noms Unicode | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| 7Z-015 | Archive imbriquée | PASS | BLOCKED | 7z t rc=0; hashes ok 1/1 |
| 7Z-016 | Métadonnées irrécupérables (en-tête suivant mis à zéro) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| 7Z-017 | Flux indépendant intact (non solide, 1 fichier corrompu) | PASS | BLOCKED | 7z t rc=2 (erreur attendue); fichiers intacts extraits 2 (min 2) |
| 7Z-018 | Fichier partiellement décodé (solide copie, dernier corrompu) | PASS | BLOCKED | 7z t rc=2 (erreur attendue); fichiers intacts extraits 2 (min 2) |
| 7Z-019 | Nouvelle archive vérifiable (fixture saine) | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3 |
| 7Z-020 | Données irrécupérables (aléatoires) | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| SEC-001 | Traversée de répertoires | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-002 | Chemin absolu | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-003 | Lien symbolique malveillant | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-004 | Zip bomb | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-005 | Nombre excessif de fichiers (20 000) | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-006 | Profondeur excessive (200 niveaux) | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-007 | Archive malformée | PASS | BLOCKED | 7z t rc=2 (erreur attendue) |
| SEC-008 | Secret dans les journaux | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-009 | Annulation | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-010 | Espace disque insuffisant | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-011 | Collision de noms (casse) | PASS | BLOCKED | 7z t rc=0 (structure valide attendue) |
| SEC-012 | Fichiers temporaires | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-013 | Interruption | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-014 | Opérations concurrentes | N/A | BLOCKED | pas de fixture archive (comportement moteur) |
| SEC-015 | Préservation de l'original (oracle ne modifie pas) | PASS | BLOCKED | 7z t rc=0; hashes ok 3/3; original inchangé |
| RAR-001 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-002 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-003 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-004 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-005 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-006 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-007 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-008 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-009 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-010 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-011 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-012 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-013 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-014 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-015 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-016 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-017 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-018 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-019 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
| RAR-020 | (hors périmètre) | N/A | N/A | exclu par l'utilisateur |
