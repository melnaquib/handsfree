---
work_package_id: WP01
title: Plan definition types and step ids
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- FR-007
- FR-008
- NFR-001
- NFR-002
- NFR-004
planning_base_branch: feat/plan-def
merge_target_branch: feat/plan-def
branch_strategy: Planning artifacts for this mission were generated on feat/plan-def. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/plan-def unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-plan-def-01M96N9M
base_commit: 78cb3f3310e0b63382f7fdf2e3f44f5b2efd1940
created_at: '2026-12-06T21:53:01.365787+00:00'
subtasks:
- T001
- T002
- T003
- T004
phase: Implementation
history:
- at: '2026-12-06T21:55:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver/
create_intent:
- crates/hf-driver/src/plan_def_tests.rs
- crates/hf-driver/src/plan_def.rs
execution_mode: code_change
model: ''
owned_files:
- crates/hf-core/src/expr.rs
- crates/hf-driver/Cargo.toml
- crates/hf-driver/src/plan_def.rs
- crates/hf-driver/src/plan_def_tests.rs
- crates/hf-driver/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Plan definition types and step ids

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/plan-def`
- **Merge target branch**: `feat/plan-def`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No `from_def` or any conversion into a `Plan`; do not touch `plan.rs`, `Run`, `SequencePlan` or the plan MCP tools. No mention of the reference project in docs.
- Read first: `kitty-specs/plan-def-01M96N9M/spec.md` and `plan.md`.

## Subtasks

### T001 – Tests first
`plan_def_tests.rs`: id parse/print round trip; invalid ids (`""`, `0`, `1.0`, `01`, `1..2`, `1.`, `.1`, `#2`, `1#0`, `1#02`, `a`, `1#`) rejected with a specific `StepIdError`; `child`, `with_pass`, `depth`, `parent`; serde of `StepId` is a string; `assign_ids` on a nested plan (sequence, loop, branch with then/else); JSON round trip of a plan with all four kinds; defaults of a step with only `title`; unknown member and unknown `kind` rejected; `schema_for!(PlanDef)` JSON contains the id pattern.

### T002 – Dependencies
`Serialize` on `hf_core::Expr`; `schemars = { workspace = true }` in `hf-driver`.

### T003 – Types
`plan_def.rs` as in plan.md, documented; `mod plan_def;` and a `pub use` line in `lib.rs`.

### T004 – Gate
`cargo fmt --check`; `cargo clippy -p hf-driver -p hf-core --all-targets -- -D warnings`; `cargo test -p hf-driver -p hf-core`.

## Definition of Done

- Every FR-001..FR-008 has a test; gate passes; no existing plan code changed.

## Reviewer guidance

- Check the diff outside `plan_def*` is only the `Expr` derive, the Cargo edge and `lib.rs` lines.

## Activity Log

- 2026-12-06T21:55:00Z – system – Prompt generated via /spec-kitty.tasks
