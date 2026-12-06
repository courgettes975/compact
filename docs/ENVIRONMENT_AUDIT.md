# Audit de l'environnement — 2026-12-06

Mesuré par commandes réelles sur la machine de développement (Windows 11 Business, AMD64, session non administrateur).

## Outils

| Outil | État |
|---|---|
| Git | 2.55.0 |
| Rust / Cargo | 1.100.0 (stable + nightly, MSVC) |
| cargo-audit, cargo-deny | présents |
| Node.js / npm | v26.13.1 / présent ; pnpm absent |
| Python | 3.15.2 ; pip 26.3 ; **pytest absent** |
| CMake | 4.4.4 |
| GitHub CLI | connecté (compte courgettes975) |
| tar | Windows tar (bsdtar) |
| **Compilateur C/C++** (gcc, clang, cl) | **absent du PATH** — MSVC Build Tools à vérifier (nécessaire à Rust MSVC) |
| **7-Zip / unrar / rar** | **absents** — bloque la génération de fixtures 7z/RAR |
| semgrep, trivy, gitleaks, osv-scanner | absents |
| Inno Setup / WiX | absents (installateur Windows) |

## Ressources

- Disques : C: 249 Go, D: 682 Go libres.
- Répertoire de livraison `C:\RLE` existe (contient d'autres projets) ; `C:\RLE\RLE-Archive` n'existe pas encore.
- Répertoire de développement : `D:\Claude\archiveur` (vide au départ).
- Droits : utilisateur standard, pas d'élévation.

## Machines distantes

macOS et Debian : non vérifiées, aucun accès autorisé établi. Tests correspondants = NOT RUN tant qu'un accès n'est pas confirmé.

## Skills

- graphify : présent (`~/.claude/skills/graphify`), lu.
- caveman : listé parmi les skills disponibles ; contenu et provenance à lire avant usage.

## Blocages et actions requises (aucune installation faite)

1. Vérifier MSVC Build Tools (`vswhere`) avant de compiler Rust.
2. Installer 7-Zip et WinRAR/rar (licence !) pour fixtures 7z/RAR — demande d'autorisation requise.
3. `pip install pytest` — à confirmer.
4. Installateur : Inno Setup ou NSIS, plus tard (phase 08).

## Mise à jour — installations (2026-12-06)

Installés/vérifiés (niveau utilisateur, sans élévation) : pytest 9.2.0, gitleaks, osv-scanner, trivy, pnpm (npm global, scripts post-install non autorisés), cargo-fuzz 0.13.2 (déjà présent).
Déjà présents, non vus dans le PATH : 7-Zip 26.03 (`C:\Program Files\7-Zip\7z.exe`), MSVC (Visual Studio 18 Community), Inno Setup (winget: déjà installé).
Échec : semgrep (pip, build de ruamel.yaml.clib; semgrep natif Windows peu supporté — utiliser WSL/CI).
Non installé volontairement : `rar`/WinRAR (logiciel propriétaire, licence payante, création RAR). Les fixtures RAR devront être fournies/pré-générées ou le test marqué BLOCKED.
