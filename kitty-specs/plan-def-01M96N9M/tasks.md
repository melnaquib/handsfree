# Tasks: Plan definition data types

Mission `plan-def-01M96N9M`. Branch `feat/plan-def` (planning base and merge target). Two work packages.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests in `plan_def_tests.rs`: id parse/print/invalid, helpers, assign, JSON round-trip, defaults, unknown member, schema pattern | WP01 | |
| T002 | `hf-core`: `Serialize` on `Expr`; `hf-driver`: `schemars` edge in Cargo.toml | WP01 | |
| T003 | `plan_def.rs`: `StepId`, `StepIdError`, `PlanDef`, `Node`, block structs, `StepSpec`, enums, `assign_ids`; declare and re-export in `lib.rs` | WP01 | |
| T004 | Gate: fmt, clippy -D warnings and tests for hf-driver and hf-core | WP01 | |
| T005 | `docs/drivers/plan-def.md` and the link in `docs/drivers/README.md` | WP02 | |
| T006 | Update bead hf-coy.7 notes; final gate | WP02 | |

## Work Packages

### WP01 - plan definition types and step ids (priority P1)
- Goal: FR-001 to FR-008, NFR-001, NFR-002, NFR-004.
- Included subtasks: T001 T002 T003 T004
- Dependencies: none. Risks: schemars 1.0 manual `JsonSchema` for `StepId`; internally tagged enum with newtype struct variants and `deny_unknown_fields`.

### WP02 - documentation and bead (priority P2)
- Goal: FR-009, NFR-003.
- Included subtasks: T005 T006
- Dependencies: WP01.

## Dependencies and parallelism

WP01 then WP02.

## MVP scope

WP01.
