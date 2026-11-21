---
work_package_id: WP01
title: Record, pause, stop menu and run control hook
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- NFR-001
- NFR-002
planning_base_branch: feat/gui-run-control
merge_target_branch: feat/gui-run-control
branch_strategy: Planning artifacts for this mission were generated on feat/gui-run-control. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-run-control unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-run-control-01M7Y19B
base_commit: 31c02ebc7fa0a1490c2bf90f3c706b842fb0da91
created_at: '2026-11-21T03:10:12.682836+00:00'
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
create_intent:
- crates/handsfree/src/run_control.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/run_control.rs
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/lib.rs
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Record, pause, stop menu and run control hook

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
- **Planning base branch**: `feat/gui-run-control`
- **Merge target branch**: `feat/gui-run-control`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-run-control-01M7Y19B/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

Record, Pause and Stop menu items driven by a state machine and a RunControl hook (FR-001..FR-005).

## Subtasks

### T001 – State machine (test first)
`run_control.rs`: `RunState`, `transition(state, MenuAction) -> Option<RunState>` (Record: Idle|Paused to Recording; Pause: Recording to Paused; Stop: Recording|Paused to Idle; everything else None). Test every pair of state and action.

### T002 – RunControl trait and placeholder
`trait RunControl: Debug { fn record(&mut self)->Result<(),String>; fn pause(&mut self)->Result<(),String>; fn stop(&mut self)->Result<(),String>; }` and `PlaceholderControl` (logs with tracing, returns Ok). Test the placeholder.

### T003 – Menu items and enabled rule
`MenuAction::{Record, Pause, Stop}` (labels `Record`, `Pause`, `Stop`) in `menu_items()`; `is_enabled(action, state) -> bool` (true for non-run actions; for run actions true iff `transition` is Some). Tests.

### T004 – App wiring
`HandsfreeApp` holds `run_state` and `control: Box<dyn RunControl>` (default placeholder; `with_control` for tests). `apply(Record|Pause|Stop)`: if enabled call the control; Ok moves the state, Err keeps it and sets `status`. The egui menu uses `add_enabled(is_enabled(..), ..)`. Tests with a fake control: transitions, failure keeps state; kittest: Pause and Stop disabled when idle.

### T005 – Docs and gate
`docs/help/README.md`: the Record, Pause, Stop items (hooks for the upcoming run engine). `make quality-gate`.

## Definition of Done

- Menu has Record, Pause, Stop with correct enabled states; transitions tested; failures keep state.
- Tests headless; no new dependency; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: the app never records anything itself; it only calls the RunControl hook.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
