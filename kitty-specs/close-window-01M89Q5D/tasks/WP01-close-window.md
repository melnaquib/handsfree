---
work_package_id: WP01
title: close_window step
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- NFR-001
- NFR-002
- NFR-003
planning_base_branch: feat/close-window
merge_target_branch: feat/close-window
branch_strategy: Planning artifacts for this mission were generated on feat/close-window. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/close-window unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-close-window-01M89Q5D
base_commit: 5c8125bb1fe2ac02671e624f049a375e96158101
created_at: '2026-11-25T16:04:48.963433+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
- T006
phase: Implementation
history:
- at: '2026-11-25T16:00:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/hf-driver-a11y/src/action.rs
- crates/hf-driver-a11y/src/acting.rs
- crates/hf-driver-a11y/src/steps.rs
- crates/hf-driver-a11y/src/approval_ops.rs
- crates/hf-driver-a11y/tests/actions.rs
- crates/hf-driver-a11y/tests/steps.rs
- crates/hf-driver-a11y/tests/common/mod.rs
- crates/handsfree/src/approval_bridge.rs
- docs/drivers/a11y/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – close_window step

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
- **Planning base branch**: `feat/close-window`
- **Merge target branch**: `feat/close-window`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation.
- No `unwrap` or `expect` outside test code. Public items documented. Typed errors.
- No new dependency. `make quality-gate` must pass before review; tests that need a display are `#[ignore]`.
- Stay inside `owned_files`; a small justified edit outside is allowed with a one-line Activity Log note.
- Read first: `kitty-specs/close-window-01M89Q5D/spec.md`, `plan.md`, `docs/drivers/README.md`, `docs/drivers/a11y/README.md`.

## Objectives & Success Criteria

`close_window` goes through the one enforcement path and closes a window by its Close button, else `Element::close()`, reporting honestly (FR-001 to FR-006).

## Subtasks

### T001 – Kind and variant (test first)
`action.rs`: `ActionKind::CloseWindow` (add to `ALL`, which becomes 11 entries; update its length and any test that counts kinds) and `Action::CloseWindow { window: WindowId }` with `kind()`. Tests in `action.rs`/`policy.rs`: default policy asks for the new kind.

### T002 – Validate, describe, audit
`acting.rs` `validate`: resolve the window with `window_el`; refuse (typed error) when the element is not a window role. `describe`: `Close window <name quoted>` using the element label. `target_of`: the window id. Check the exhaustive matches in `approval_ops.rs` and `crates/handsfree/src/approval_bridge.rs` (a `_` arm there: the new kind must show as an approval; make the match exhaustive if cheap).

### T003 – Perform
`perform`: find the Close button below the window: breadth-first, depth cap 8, role button, name exactly `Close`, shallowest first; if found and it has an accessibility action among `CLICK_ACTIONS`, run it (`do_action`) and report reason `pressed the window's Close button`; if no button, call `Element::close()`; map an xa11y `Unsupported` to `ActionError::Unsupported("this window cannot be closed with accessibility alone")` (or the existing variant that fits). Result: dispatched, `Verified::Unverifiable`, reason names the method and says the app may ask to save.

### T004 – Step and matrix
`steps.rs`: `pub fn close_window(target, _args, ctx)` -> `Action::CloseWindow` via `run`; register with `step_act!`; update the `the_ops_register_without_conflicts` expected list. `tests/steps.rs` `act_case`: add `close_window` (target a window id) so the enforcement matrix covers it.

### T005 – Tests
`tests/common/mod.rs`: let the overlay add a synthetic child button named `Close` (role button, action `press`) under "Second Window" and record its press in `calls()`. `tests/actions.rs`: (1) approved close of "Second Window" presses the synthetic Close button; (2) "Main Window" (no Close button) falls back to `close` (the mock records it); (3) the close fails as unsupported -> clear error (use `MockProvider::refuse_node` or equivalent); (4) default policy and no approver sends nothing; a node id that is not a window is refused; (5) audit has one record with the window id.

### T006 – Docs and gate
`docs/drivers/a11y/README.md`: the step, the two methods, English-only name, save prompts, GNOME Wayland vs X11. `make quality-gate`.

## Definition of Done

- `close_window` listed in `driver_caps`, goes through policy/approval/audit, both layers tested on the mock, docs updated, `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: no bypass of `execute`; approval text names the window; result never claims the window is gone.

## Activity Log

- 2026-11-25T16:00:00Z – system – Prompt generated via /spec-kitty.tasks
