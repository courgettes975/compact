# Benchmarks (mesures réelles)

Machine : Windows-11-10.0.26300-SP0, 16 cœurs logiques. Binaire `compact-cli` **release**, 3 passes (médiane). 7-Zip = `7z.exe` du système sur les mêmes données. Durées dépendantes de la machine ; une seule machine testée.

## texte (sources Rust) — 40.1 Mo

| Moteur | Format/niveau | Taille (Mo) | Ratio | Médiane (ms) | Débit (Mo/s) | Vérifié |
|---|---|---|---|---|---|---|
| Compact | zip 1 | 10.08 | 0.251 | 792 | 51 | True |
| Compact | zip 6 | 6.73 | 0.168 | 1099 | 36 | True |
| Compact | zip 9 | 6.61 | 0.165 | 1658 | 24 | True |
| Compact | 7z 1 | 6.28 | 0.157 | 3298 | 12 | True |
| Compact | 7z 6 | 5.57 | 0.139 | 14275 | 3 | True |
| Compact | tar.gz 6 | 6.23 | 0.155 | 1297 | 31 | True |
| Compact | tar.xz 6 | 2.26 | 0.056 | 12022 | 3 | True |
| 7-Zip | 7z mx1 | 5.39 | 0.135 | 423 | 95 | (non relu) |
| 7-Zip | 7z mx6 | 2.31 | 0.058 | 5216 | 8 | (non relu) |
| 7-Zip | zip mx1 | 7.03 | 0.175 | 349 | 115 | (non relu) |
| 7-Zip | zip mx6 | 6.45 | 0.161 | 695 | 58 | (non relu) |

## mixte (binaires + JS + PNG) — 21.2 Mo

| Moteur | Format/niveau | Taille (Mo) | Ratio | Médiane (ms) | Débit (Mo/s) | Vérifié |
|---|---|---|---|---|---|---|
| Compact | zip 1 | 11.13 | 0.524 | 155 | 137 | True |
| Compact | zip 6 | 9.25 | 0.436 | 329 | 65 | True |
| Compact | zip 9 | 8.99 | 0.423 | 674 | 31 | True |
| Compact | 7z 1 | 7.94 | 0.374 | 1907 | 11 | True |
| Compact | 7z 6 | 7.41 | 0.349 | 7167 | 3 | True |
| Compact | tar.gz 6 | 9.23 | 0.435 | 367 | 58 | True |
| Compact | tar.xz 6 | 6.82 | 0.321 | 7712 | 3 | True |
| 7-Zip | 7z mx1 | 7.68 | 0.361 | 270 | 79 | (non relu) |
| 7-Zip | 7z mx6 | 6.55 | 0.308 | 2305 | 9 | (non relu) |
| 7-Zip | zip mx1 | 9.18 | 0.432 | 241 | 88 | (non relu) |
| 7-Zip | zip mx6 | 8.86 | 0.417 | 943 | 23 | (non relu) |

## incompressible (aléatoire) — 40.0 Mo

| Moteur | Format/niveau | Taille (Mo) | Ratio | Médiane (ms) | Débit (Mo/s) | Vérifié |
|---|---|---|---|---|---|---|
| Compact | zip 1 | 42.19 | 1.055 | 399 | 100 | True |
| Compact | zip 6 | 40.01 | 1.000 | 695 | 58 | True |
| Compact | zip 9 | 40.01 | 1.000 | 846 | 47 | True |
| Compact | 7z 1 | 40.00 | 1.000 | 10575 | 4 | True |
| Compact | 7z 6 | 40.00 | 1.000 | 13548 | 3 | True |
| Compact | tar.gz 6 | 40.01 | 1.000 | 761 | 53 | True |
| Compact | tar.xz 6 | 40.01 | 1.000 | 16854 | 2 | True |
| 7-Zip | 7z mx1 | 40.00 | 1.000 | 686 | 58 | (non relu) |
| 7-Zip | 7z mx6 | 40.00 | 1.000 | 2175 | 18 | (non relu) |
| 7-Zip | zip mx1 | 40.00 | 1.000 | 245 | 163 | (non relu) |
| 7-Zip | zip mx6 | 40.00 | 1.000 | 277 | 145 | (non relu) |
