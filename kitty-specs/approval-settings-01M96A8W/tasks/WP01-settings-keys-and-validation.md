---
work_package_id: WP01
title: Settings keys and validation
dependencies: []
requirement_refs:
- FR-001
- FR-002
planning_base_branch: feat/approval-settings
merge_target_branch: feat/approval-settings
branch_strategy: Planning artifacts for this mission were generated on feat/approval-settings. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/approval-settings unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-approval-settings-01M96A8W
base_commit: a30325bcd8e425eb16019f260fef9fc4754b6b0d
created_at: '2026-12-06T18:40:31.507886+00:00'
subtasks:
- T001
- T002
- T003
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-config/src/
execution_mode: code_change
owned_files:
- crates/hf-config/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 - Settings keys and validation

## Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load `implementer-ivan` (role `implementer`, agent `claude`).

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/approval-settings`
- **Merge target branch**: `feat/approval-settings`

## Project rules that apply to every subtask

- Test first (directive 034). No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr` or `PlanExpr`. Every new public item documented.
- `cargo fmt`, `cargo clippy -p <crates> --all-targets -- -D warnings` and the tests of the changed crates must pass.
- Commit only your own files (targeted staging), with the repo's attribution lines.
- Do not wire the approval dialog into the driver (bead hf-kkz.11).

## Objectives & Success Criteria

Requirements: FR-001, FR-002. See `spec.md`, `plan.md` and `data-model.md` in the mission folder.

## Subtasks

### T001
Failing tests in `hf-config`: defaults (120, at_start); a TOML with the keys parses; keys missing use defaults; an unknown key and an unknown mode (`per_op`) are errors; zero timeout is refused on `validate`, `load_from` and `save_to` naming `run.approval_timeout_secs`; save then load round trip.

### T002
Add `SequenceApproval` (None, AtStart, PerStepAct, PerStep; `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default`; `snake_case`; documented) and `Run.approval_timeout_secs: u64`, `Run.sequence_approval: SequenceApproval`, defaults 120 and `AtStart`, `Run::approval_timeout() -> Duration`.

### T003
Add the zero check to `Settings::validate`; fix every struct literal of `Run` in the workspace (`cargo build --workspace --all-targets`).

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
