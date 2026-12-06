---
work_package_id: WP02
title: Settings dialog
dependencies:
- WP01
requirement_refs:
- FR-003
planning_base_branch: feat/approval-settings
merge_target_branch: feat/approval-settings
branch_strategy: Planning artifacts for this mission were generated on feat/approval-settings. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/approval-settings unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-approval-settings-01M96A8W
base_commit: a30325bcd8e425eb16019f260fef9fc4754b6b0d
created_at: '2026-12-06T18:49:43.703549+00:00'
subtasks:
- T004
- T005
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-gui/src/
execution_mode: code_change
owned_files:
- crates/hf-gui/src/settings_dialog.rs
- crates/hf-gui/src/settings_dialog_tests.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 - Settings dialog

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

Requirements: FR-003. See `spec.md`, `plan.md` and `data-model.md` in the mission folder.

## Subtasks

### T004
Failing tests: the Run tab shows labels "Approval timeout (s)" and "Sequence approval" (add to the label list); a draft with timeout 0 is refused with nothing written; a changed mode and timeout are saved and reloaded.

### T005
Add to the Run card, after Plan max time: a `DragValue` (range 1..=86_400) for the timeout and a `Select` over the four modes with human labels. Minimal edit: this file is shared with sibling missions.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
