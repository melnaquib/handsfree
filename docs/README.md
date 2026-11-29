# Docs index

Single entry point for all project documentation. Keep this file an index only: link, do not duplicate.

## Read order (new humans and agents)
1. [Contributing](../CONTRIBUTING.md)
2. [Backlog v1](backlog/v1.md)
3. [Architecture](architecture.md)
4. [ADR index](adr/)
5. [Tech stack](tech-stack/README.md)

## Map
| Path | Purpose | Version |
|---|---|---|
| [help/](../help/) | User-facing documentation (repo root) | all |
| [backlog/](backlog/) | Product backlog per version | v0, v1, v2 |
| [architecture.md](architecture.md) | System map: parts, flow, invariants | all |
| [adr/](adr/) | Architecture decision records | all |
| [tech-stack/](tech-stack/README.md) | Tech stack (single source of truth), plus guides and external references (pmcp, GUI theming) | all |
| [tech-stack/gui.md](tech-stack/gui.md) | GUI principles: library first, plain functions, brand, done means run | all |
| [drivers/](drivers/README.md) | Driver guides: the shared driver crate (steps, caps) and the accessibility driver (scope, selectors, actions) | all |
| [security/](security/) | Permissions | all |
| [naming.md](naming.md) | Naming conventions | all |
| [glossary.md](glossary.md) | Shared terms | all |

## Status legend
Docs: `draft` | `accepted` | `superseded`. ADRs: `proposed` | `accepted` | `superseded by ADR-NNNN`.

## Rules
- Update this index when a doc is added, moved, or superseded.
- Use relative links.
