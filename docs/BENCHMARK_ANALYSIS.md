# Analyse des benchmarks (jalon 0.9.0)

Données brutes : [Benchmarks/BENCHMARKS.md](../Benchmarks/BENCHMARKS.md), `Benchmarks/bench.json`. Reproductible : `python tests/benchmarks/run_bench.py`.
Une seule machine (Windows 11, 16 cœurs logiques), 3 passes, médiane. Chiffres indicatifs, non généralisables.

## Constats honnêtes

| Sujet | Mesure | Lecture |
|---|---|---|
| ZIP deflate | Compact zip 6 sur texte : 1,1 s, ratio 0,168 ; 7-Zip zip mx6 : 0,7 s, ratio 0,161 | même ordre de grandeur ; 7-Zip ~1,5× plus rapide, ratio légèrement meilleur |
| 7z (LZMA2) | Compact 7z 6 sur texte : **14,3 s, ratio 0,139** ; 7-Zip mx6 : **5,2 s, ratio 0,058** | **Compact nettement moins bon** : ~2,7× plus lent et ~2,4× plus gros. Cause probable (non démontrée) : encodeur/paramètres du crate utilisé, pas de dictionnaire large, pas de multi-thread, pas de filtre BCJ. |
| TAR.XZ | Compact xz 6 : ratio 0,056 en 12 s | bon ratio (LZMA solide), lent |
| Incompressible | zip 1 : ratio 1,055 (+5,5 %) | surcoût du deflate niveau 1 sur données aléatoires ; 7-Zip stocke sans surcoût. À améliorer (détection « stored »). |
| Vérification | toutes les archives Compact relues avec succès (colonne « Vérifié ») | intégrité OK sur les 3 jeux |

## Conclusion
Le ZIP est compétitif ; le **7z de Compact n'est pas au niveau de 7-Zip** (vitesse et ratio). À ne pas présenter comme équivalent. Pistes (non faites) : régler dictionnaire/préréglage LZMA2, paralléliser par blocs, ajouter filtres BCJ/Delta, stocker les blocs incompressibles en ZIP.
Non mesuré : mémoire, extraction, gros volumes (> 1 Go), disque HDD, autres OS.
