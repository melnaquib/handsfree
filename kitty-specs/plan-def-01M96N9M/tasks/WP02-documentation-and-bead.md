---
work_package_id: WP02
title: Documentation and bead
dependencies:
- WP01
requirement_refs:
- FR-009
- NFR-003
planning_base_branch: feat/plan-def
merge_target_branch: feat/plan-def
branch_strategy: Planning artifacts for this mission were generated on feat/plan-def. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/plan-def unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-plan-def-01M96N9M
base_commit: 78cb3f3310e0b63382f7fdf2e3f44f5b2efd1940
created_at: '2026-12-06T21:57:49.939947+00:00'
subtasks:
- T005
- T006
phase: Polish
history:
- at: '2026-12-06T21:55:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: docs/
create_intent:
- docs/drivers/plan-def.md
execution_mode: code_change
model: ''
owned_files:
- docs/drivers/plan-def.md
- docs/drivers/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Documentation and bead

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/plan-def`
- **Merge target branch**: `feat/plan-def`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No `from_def` or any conversion into a `Plan`; do not touch `plan.rs`, `Run`, `SequencePlan` or the plan MCP tools. No mention of the reference project in docs.
- Read first: `kitty-specs/plan-def-01M96N9M/spec.md` and `plan.md`.

## Subtasks

### T005 – Docs
`docs/drivers/plan-def.md`: short; the types, the JSON form with an example, step id rules, and a clear statement that these types are not loadable into a `Plan` yet. Link it from the Guides line of `docs/drivers/README.md`.

### T006 – Bead and final gate
Update the notes of bead hf-coy.7 (`BEADS_DIR=<repo>/.local/.beads`). Run fmt, clippy and tests as in WP01.

## Definition of Done

- Doc matches the code (names, defaults); link works; gate passes.

## Reviewer guidance

- Compare each doc claim with the code; no mention of the reference project.

## Activity Log

- 2026-12-06T21:55:00Z – system – Prompt generated via /spec-kitty.tasks
