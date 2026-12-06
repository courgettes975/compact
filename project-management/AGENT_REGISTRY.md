# Registre des agents

Orchestrateur = session Claude Code (non compté). Agents définis ci-dessous; exécution réelle via l'outil Agent, sinon séquentielle.

| ID | Rôle | Responsabilité | Livrables |
|---|---|---|---|
| A01 | Architecte logiciel | Architecture, modules, interfaces, décisions | docs/ARCHITECTURE.md, MODULE_INTERFACES.md, TECHNICAL_DECISIONS.md, CODING_STANDARDS.md |
| A02 | Expert Rust | Workspace Cargo, backend, CLI, erreurs, tâches | backend/ |
| A03 | Expert C/C++ | Bibliothèques natives, FFI, ABI | backend/native/, docs/FFI_DESIGN.md |
| A04 | Expert TypeScript | Frontend, états, i18n, tests | frontend/src/ |
| A05 | Expert Tauri | Intégration front/back, commandes, permissions | frontend/src-tauri/ |
| A06 | Expert Qt | Évaluation Qt 6 vs Tauri (évaluation seulement) | docs/QT_VS_TAURI.md |
| A07 | Expert compression | Formats, moteurs, multivolumes | docs/FORMAT_SUPPORT_MATRIX.md |
| A08 | Expert réparation | Diagnostic, réparation, récupération ZIP/7z/RAR | backend/src/archive_repair/ |
| A09 | Expert cybersécurité | Menaces, audit, fuzzing, validation chemins | docs/THREAT_MODEL.md |
| A10 | Expert UX/UI | Design system Apple-like, parcours, accessibilité | docs/UX_SPECIFICATION.md |
| A11 | Expert DevOps | Audit environnements, scripts setup | docs/ENVIRONMENT_AUDIT.md, scripts/ |
| A12 | Expert CI/CD | GitHub Actions, rapports, SHA-256 | .github/workflows/ |
| A13 | Expert packaging | Installateurs, portable, nommage | docs/PACKAGING_STRATEGY.md |
| A14 | Ingénieur QA | 75 scénarios, fixtures, rapports | tests/, docs/TEST_STRATEGY.md |
| A15 | Expert licences | Audit licences, restrictions RAR, notices | docs/LICENSE_AUDIT.md |

