---
work_package_id: WP02
title: Node info by id, shaping and redaction
dependencies:
- WP01
requirement_refs:
- FR-007
planning_base_branch: feat/thin-selector-layer
merge_target_branch: feat/thin-selector-layer
branch_strategy: Planning artifacts for this mission were generated on feat/thin-selector-layer. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/thin-selector-layer unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-thin-selector-layer-01M7ZW4N
base_commit: d65cc3826de566d1c305ac273f4d0fa84ec36111
created_at: '2026-11-21T20:28:30.824158+00:00'
subtasks:
- T006
- T007
- T008
- T009
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/shape.rs
- crates/hf-driver-a11y/tests/node.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/shape.rs
- crates/hf-driver-a11y/tests/node.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 – Node info by id, shaping and redaction

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/thin-selector-layer`
- **Merge target branch**: `feat/thin-selector-layer`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap`/`expect` outside test code. Library errors use `thiserror`.
- Only `xa11y =0.16.1` (normal dependency; dev feature `test-support`), `serde`, `serde_json`, `thiserror`. No regex or other crate.
- `make quality-gate` must pass. Real-desktop tests are `#[ignore]`d.
- Do not edit other crates and do not touch branch `feat/driver-a11y-actions`. A one-line edit outside `owned_files` (`lib.rs` `pub mod`, `error.rs`) is allowed with a note in the Activity Log.
- Read first: `kitty-specs/thin-selector-layer-01M7ZW4N/spec.md`, `plan.md`, `research.md`, `data-model.md`, and the xa11y sources in `~/.cargo/registry/src/*/xa11y-core-0.16.1` (`selector.rs`, `locator.rs`, `capture.rs`, `app.rs`, `element.rs`, `mock.rs`).

## Objectives & Success Criteria

Node info by id, shaping and redaction (FR-007). Node info works on the mock; redaction unit test passes; `make quality-gate` passes.

## Subtasks

### T006
Test first: `tests/node.rs` on the mock: node info compact and verbose; unknown id; stale id; vanished element (`check_alive` fails) gives an error, not a panic.

### T007
`shape.rs`: `node_info(generation, handle, &Element/ElementData, text: Option<String>) -> NodeInfo` (role snake_case, name, value, states list from `StateSet` as in the old backend mapping: enabled, visible, focused, active, selected, editable, focusable, modal, busy, required, plus expanded/checked/minimized/maximized/fullscreen when set, action names, bounds from `Rect`), and `shape(info, &Fields)` removing fields not asked for (same behaviour as the old `shape`).

### T008
Redaction (test first, unit test in `shape.rs` using `ElementData::for_role(Role::TextField)` with the password state on): for a password element `value` becomes `[redacted]` and `text` is `None`; a non-password keeps both.

### T009
`A11yDriver::node_infos(ids, fields, verbose)` one result per id, using `lookup`, `check_alive`, `shape.rs`. `verbose` means all fields. Add `pub mod shape;` to `lib.rs` (one-line edit outside owned files; note it).

## Definition of Done

Node info works on the mock; redaction unit test passes; `make quality-gate` passes. No unrequested dependency.

## Reviewer guidance

Check against the spec (`FR-007`), that no own selector or backend code was added back, that reads stay read only, and that tests ran on the mock without a display.
