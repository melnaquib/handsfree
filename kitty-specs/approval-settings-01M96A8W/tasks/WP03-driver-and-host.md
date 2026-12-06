---
work_package_id: WP03
title: Driver and host
dependencies:
- WP01
requirement_refs:
- FR-004
- FR-005
planning_base_branch: feat/approval-settings
merge_target_branch: feat/approval-settings
branch_strategy: Planning artifacts for this mission were generated on feat/approval-settings. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/approval-settings unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-approval-settings-01M96A8W
base_commit: a30325bcd8e425eb16019f260fef9fc4754b6b0d
created_at: '2026-12-06T18:43:24.614434+00:00'
subtasks:
- T006
- T007
- T008
- T009
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/tests/approval_settings.rs
execution_mode: code_change
owned_files:
- crates/hf-driver/src/sequence.rs
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/approval_settings.rs
- crates/handsfree/src/config.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 - Driver and host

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

Requirements: FR-004, FR-005. See `spec.md`, `plan.md` and `data-model.md` in the mission folder.

## Subtasks

### T006
Failing tests: every `SequenceApproval` variant converts to the `ApprovalMode` variant with the same serde name (in `hf-driver`); `A11yDriver::with_approval(PerStep, 30 s)` returns `PerStep` and 30 s; the default driver returns `AtStart` and 120 s; `run_sequence` with the configured `PerStep` and a requested `None` stays `PerStep`; `RunConfig::from_settings` carries both values and `a11y_driver()` has them.

### T007
`impl From<hf_config::SequenceApproval> for ApprovalMode` in `hf-driver/src/sequence.rs`.

### T008
`Inner` gets `sequence_approval` and `approval_timeout` with a manual `Default` (at_start, 120 s); `A11yDriver::with_approval(impl Into<ApprovalMode>, Duration)`, `approval_timeout()`, and `Driver::sequence_approval` returning the stored mode.

### T009
`RunConfig` gets `sequence_approval: SequenceApproval` and `approval_timeout: Duration` from `Settings`, and `a11y_driver() -> A11yDriver`. No new dependency.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
