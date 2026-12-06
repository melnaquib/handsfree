---
work_package_id: WP04
title: Docs
dependencies:
- WP02
- WP03
requirement_refs:
- FR-006
planning_base_branch: feat/approval-settings
merge_target_branch: feat/approval-settings
branch_strategy: Planning artifacts for this mission were generated on feat/approval-settings. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/approval-settings unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-approval-settings-01M96A8W
base_commit: a30325bcd8e425eb16019f260fef9fc4754b6b0d
created_at: '2026-12-06T18:56:44.451271+00:00'
subtasks:
- T010
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: docs/
execution_mode: code_change
owned_files:
- docs/drivers/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 - Docs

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

Requirements: FR-006. See `spec.md`, `plan.md` and `data-model.md` in the mission folder.

## Subtasks

### T010
Find the docs that describe settings keys and the a11y driver (grep for plan_max_time_secs in docs and READMEs; docs/drivers/a11y) and add the two keys, defaults, the validation rule and `A11yDriver::with_approval`. Minimal edits to shared tables.

## Definition of Done

- Subtasks marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of the touched crates pass.

## Reviewer guidance

Check each requirement has a test and the edit to shared files is minimal.

## Activity Log
