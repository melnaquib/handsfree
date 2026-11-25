---
work_package_id: WP01
title: Toolkit-neutral tray glue
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-004
- FR-007
- NFR-004
planning_base_branch: feat/system-tray
merge_target_branch: feat/system-tray
branch_strategy: Planning artifacts for this mission were generated on feat/system-tray. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/system-tray unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-system-tray-01M89KG5
base_commit: 5c2389c538c47f41027284d0c263b92b0da402aa
created_at: '2026-11-25T15:03:14.709027+00:00'
subtasks:
- T001
- T002
- T003
- T004
phase: Implementation
history:
- at: '2026-11-25T15:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/tray.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/tray.rs
- crates/handsfree/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Toolkit-neutral tray glue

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
- **Planning base branch**: `feat/system-tray`
- **Merge target branch**: `feat/system-tray`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`. Public items are documented.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review, WITHOUT `--cfg hf_tray`. Tests that need a display are `#[ignore]`. The tray gets no GUI tests.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/system-tray-01M89KG5/spec.md`, `plan.md`, `research.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

The part of the tray that needs no toolkit: the entries of the tray menu built from the menu model, the lookup from an entry id back to a `MenuAction`, and the channel the backend will use. All of it unit-tested in the gate (FR-001, FR-002, FR-004, FR-007, NFR-004).

## Subtasks

### T001 – Tray entries (test first)
`tray.rs`: `TrayEntry { id: String, label: &'static str, action: MenuAction, enabled: bool }` and `tray_entries(state: RunState) -> Vec<TrayEntry>` built from `menu_items()` and `is_enabled`, in the same order. The id is the item's index in `menu_items()` as a string. Tests: same count, order and labels as `menu_items()`; Pause is disabled while idle; Record is enabled while idle.

### T002 – Id to action
`action_for(id: &str) -> Option<MenuAction>`: unknown ids give `None`. Test: every entry id maps back to its action; `"999"` and `""` give `None`.

### T003 – Channel
`tray_channel() -> (TraySender, TrayReceiver)`: thin wrappers over `std::sync::mpsc` carrying `MenuAction`. `TraySender::send(action)` never panics and returns whether the receiver is still there; `TrayReceiver::drain() -> Vec<MenuAction>` returns everything pending without blocking. Tests: order kept, empty drain is empty, send after the receiver is dropped returns false.

### T004 – Export and gate
Add `pub mod tray;` to `lib.rs`. `make quality-gate`.

## Definition of Done

- Entries, id lookup and channel exist with unit tests; no `tray-icon`, GTK or display needed; no new dependency.
- `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: the entry list must come from `menu_items()` (no second menu definition, C-002).

## Activity Log

- 2026-11-25T15:30:00Z – system – Prompt generated via /spec-kitty.tasks
