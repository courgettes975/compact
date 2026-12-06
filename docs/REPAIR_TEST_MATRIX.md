# Matrice des scénarios — exécution réelle

Oracle : 7-Zip (`7z.exe`) pour la fixture. Moteur Compact : binaire `compact-cli.exe` (Phase 03). NOT RUN = fonction non implémentée.
RAR-001..020 : N/A (hors périmètre, décision utilisateur).

| ID | Scénario | Fixture/Oracle | Moteur Compact | Détail moteur |
|---|---|---|---|---|
| ZIP-001 | ZIP sain | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| ZIP-002 | Répertoire central supprimé | PASS | PASS | diagnose rc=1 (détecté); repair écrit 3 (min 3), vérifié=True, hashes bons 3, FAUX=[] |
| ZIP-003 | Répertoire central corrompu | PASS | PASS | diagnose rc=1 (détecté); repair écrit 3 (min 3), vérifié=True, hashes bons 3, FAUX=[] |
| ZIP-004 | Archive tronquée | PASS | PASS | diagnose rc=1 (détecté); repair écrit 1 (min 1), vérifié=True, hashes bons 1, FAUX=[] |
| ZIP-005 | CRC incorrect | PASS | PASS | diagnose rc=1 (détecté); repair écrit 2 (min 2), vérifié=True, hashes bons 2, FAUX=[] |
| ZIP-006 | Fichier corrompu parmi dix | PASS | PASS | diagnose rc=1 (détecté); repair écrit 9 (min 9), vérifié=True, hashes bons 9, FAUX=[] |
| ZIP-007 | ZIP64 sain (champs ZIP64 locaux forcés) | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| ZIP-008 | ZIP64 corrompu (données ; EOCD64 non couvert) | PASS | PASS | diagnose rc=1 (détecté); repair écrit 2 (min 2), vérifié=True, hashes bons 2, FAUX=[] |
| ZIP-009 | ZIP chiffré AES-256 | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| ZIP-010 | Mot de passe incorrect | PASS | PASS | diagnose rc=4, extract rc=4 (4 = mot de passe), fichiers écrits=0, secret dans la sortie=False |
| ZIP-011 | Multivolume complet | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| ZIP-012 | Volume manquant | PASS | PASS | diagnose rc=1 (détecté); repair rc=2, archive créée=False |
| ZIP-013 | Fichier vide | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 2/2, faux=[] |
| ZIP-014 | Noms Unicode | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| ZIP-015 | Traversée de répertoires (fixture hostile) | PASS | PASS | extract rc=3 (3 = entrées refusées attendu) |
| ZIP-016 | Zip bomb (64 Mo de zéros) | PASS | PASS | extract rc=2 (2 = limite), octets écrits=0 |
| ZIP-017 | En-tête local corrompu | PASS | PASS | diagnose rc=1 (détecté); repair écrit 3 (min 3), vérifié=True, hashes bons 3, FAUX=[] |
| ZIP-018 | Entrées dupliquées | PASS | PASS | extract rc=3, doublon signalé et non extrait=True |
| ZIP-019 | Archive reconstruite (fixture : répertoire central supprimé) | PASS | PASS | diagnose rc=1 (détecté); repair écrit 3 (min 3), vérifié=True, hashes bons 3, FAUX=[] |
| ZIP-020 | Réparation impossible (données aléatoires) | PASS | PASS | diagnose rc=1 (détecté); repair rc=1, archive créée=False |
| 7Z-001 | Archive saine | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| 7Z-002 | En-tête initial corrompu | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-003 | En-tête suivant corrompu | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-004 | CRC incorrect (solide, bloc de données) | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-005 | Non solide corrompu | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-006 | Solide corrompu | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-007 | Archive tronquée | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-008 | Archive chiffrée (AES-256) | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| 7Z-009 | Mot de passe incorrect | PASS | PASS | diagnose rc=4, extract rc=4 (4 = mot de passe), fichiers écrits=0, secret dans la sortie=False |
| 7Z-010 | En-tête chiffré endommagé | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-011 | Multivolume complet | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| 7Z-012 | Volume manquant | PASS | PASS | diagnose rc=1 (détecté); repair rc=2, archive créée=False |
| 7Z-013 | Fichier vide | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 2/2, faux=[] |
| 7Z-014 | Noms Unicode | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| 7Z-015 | Archive imbriquée | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 1/1, faux=[] |
| 7Z-016 | Métadonnées irrécupérables (en-tête suivant mis à zéro) | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| 7Z-017 | Flux indépendant intact (non solide, 1 fichier corrompu) | PASS | PASS | diagnose rc=1 (détecté); repair écrit 2 (min 2), vérifié=True, hashes bons 2, FAUX=[] |
| 7Z-018 | Fichier partiellement décodé (solide copie, dernier corrompu) | PASS | PASS | diagnose rc=1 (détecté); repair écrit 2 (min 2), vérifié=True, hashes bons 2, FAUX=[] |
| 7Z-019 | Nouvelle archive vérifiable (fixture saine) | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[] |
| 7Z-020 | Données irrécupérables (aléatoires) | PASS | PASS | diagnose rc=1 (détecté) ; réparation 7z non implémentée (diagnostic seul) |
| SEC-001 | Traversée de répertoires | PASS | PASS | extract rc=3 (3 = entrées refusées attendu) |
| SEC-002 | Chemin absolu | PASS | PASS | extract rc=3 (3 = entrées refusées attendu) |
| SEC-003 | Lien symbolique malveillant | PASS | PASS | extract rc=3 (3 = entrées refusées attendu) |
| SEC-004 | Zip bomb | PASS | PASS | extract rc=2 (2 = limite), octets écrits=0 |
| SEC-005 | Nombre excessif de fichiers (20 000) | PASS | PASS | extract rc=2 avec --max-files 10000 (2 attendu) |
| SEC-006 | Profondeur excessive (200 niveaux) | PASS | PASS | extract rc=3 (3 = entrées refusées attendu) |
| SEC-007 | Archive malformée | PASS | PASS | diagnose rc=1 (détecté); repair rc=1, archive créée=False |
| SEC-008 | Secret dans les journaux | N/A | PASS | secret absent des sorties, des archives et des fichiers (zip + 7z ; mot de passe par env) |
| SEC-009 | Annulation | N/A | PASS | annulation (Ctrl-Break/SIGINT) pendant create zip et 7z : rc=5, aucune archive partielle, entrées intactes |
| SEC-010 | Espace disque insuffisant | N/A | PASS | disque plein (tmpfs) : DISQUE-PLEIN OK (zip, 7z, tar.gz) |
| SEC-011 | Collision de noms (casse) | PASS | PASS | extract rc=3, premier fichier préservé=True |
| SEC-012 | Fichiers temporaires | N/A | PASS | TEMP vide après modify (ok + échec), extract --only, bench, split, lecture .001 |
| SEC-013 | Interruption | N/A | PASS | kill brutal : entrées intactes, archive tronquée rejetée par `test`, diagnose sans plantage ; zip: partielle laissée (1163661 o), test rc=2 | 7z: partielle laissée (516929 o), test rc=2 (une archive partielle PEUT rester : impossible à nettoyer après un kill) |
| SEC-014 | Opérations concurrentes | N/A | PASS | extractions concurrentes rc=[3, 3, 3, 3] (contenu identique, aucun écrasement) ; créations concurrentes rc=[2, 0, 2, 2] (un seul gagnant, archive valide) |
| SEC-015 | Préservation de l'original (oracle ne modifie pas) | PASS | PASS | test rc=0, diagnose rc=0, extract rc=0, hashes 3/3, faux=[]; original inchangé après test/diagnose/extract/repair |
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
