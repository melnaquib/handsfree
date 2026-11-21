---
work_package_id: WP01
title: gui.enabled setting, GuiOutcome, run stops on Closed
dependencies: []
requirement_refs:
- FR-001
- FR-004
- FR-005
planning_base_branch: feat/gui-shell
merge_target_branch: feat/gui-shell
branch_strategy: Planning artifacts for this mission were generated on feat/gui-shell. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-shell unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-shell-01M7XZBN
base_commit: ff89f3a08a5ba97e2522f1d23beebe8097b8eab6
created_at: '2026-11-21T02:37:02.809115+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/settings.rs
- crates/handsfree/src/gui.rs
- crates/handsfree/src/run.rs
- crates/handsfree/src/config.rs
- crates/handsfree/tests/settings.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – gui.enabled setting, GuiOutcome, run stops on Closed

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Review Feedback

Check the `review_ref` in the Activity Log below or `spec-kitty agent tasks status`. Address every feedback item before declaring this work package done.

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/gui-shell`
- **Merge target branch**: `feat/gui-shell`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-shell-01M7XZBN/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

`Settings.gui.enabled`, a `GuiOutcome`, and a run loop that stops when the GUI reports Closed (FR-001, FR-004, FR-005).

## Subtasks

### T001 – gui setting (test first)
Add `Gui { enabled: bool }` (default true, `deny_unknown_fields`) as `Settings.gui`; update data-model docs in help later (WP02). Tests: default true; partial file; unknown key under `[gui]` reported.

### T002 – GuiOutcome (test first)
In `gui.rs`: `pub enum GuiOutcome { Detached, Closed }`; `GuiLauncher::start(&self) -> Result<GuiOutcome, GuiError>`; `PlaceholderGui` returns `Detached`; `start_gui(&dyn GuiLauncher) -> GuiOutcome` returns `Detached` after a warning on failure. Update existing tests.

### T003 – RunConfig.start_gui from settings
`RunConfig::from_settings` sets `start_gui = settings.gui.enabled`; test.

### T004 – run stops on Closed (test first)
In `run.rs`, after `start_gui` returns `Closed`, skip waiting: stop HTTP and return `EXIT_OK`; `Detached` waits as before. Tests with a fake launcher returning `Closed` (run_with returns 0 promptly even with a stop future that never resolves) and `gui disabled` (hook not called).

### T005 – Gate
`make quality-gate`.

## Definition of Done

- `gui.enabled` exists with default true; Closed stops the run; Detached unchanged.
- No new dependency; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: placeholder behaviour is unchanged; a failed GUI still only warns.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
