---
work_package_id: WP04
title: Tree listing through xa11y capture, with caps
dependencies:
- WP03
requirement_refs:
- FR-005
planning_base_branch: feat/thin-selector-layer
merge_target_branch: feat/thin-selector-layer
branch_strategy: Planning artifacts for this mission were generated on feat/thin-selector-layer. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/thin-selector-layer unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-thin-selector-layer-01M7ZW4N
base_commit: d65cc3826de566d1c305ac273f4d0fa84ec36111
created_at: '2026-11-21T20:36:37.109889+00:00'
subtasks:
- T014
- T015
- T016
- T017
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/tree.rs
- crates/hf-driver-a11y/tests/tree.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/tree.rs
- crates/hf-driver-a11y/tests/tree.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 – Tree listing through xa11y capture, with caps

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

Tree listing through xa11y capture, with caps (FR-005). Tree listing is bounded by xa11y capture and our caps on the mock; `make quality-gate` passes.

## Subtasks

### T014
Test first `tests/tree.rs` on the mock: tree of a window with depth cap (deeper levels cut, `truncated`), node cap (exactly N nodes, `truncated`), requested above the hard caps (`clamped`), fields shaping (only requested fields; `text` as a returned field), compact serialisation omits empties, byte cap truncation.

### T015
`tree.rs`: `list_window_nodes(windows, limits, fields)` (no selector) = for each window id (current generation, via `lookup`) `element.capture(&CaptureOptions::new().max_depth(depth).max_nodes(nodes).text(fields.has(Text)))`; build nested `NodeInfo` from the pre-order `Capture` (children indices); register every captured element in the id table; `truncated` = `Capture.truncated.any()` or any `children_truncated` or the byte cap; `total_seen` = captured node count. A window's own element is the root of its tree.

### T016
Unify the public listing entry point inside `tree.rs` (not `driver.rs`): `A11yDriver::list_window_nodes(windows, limits, fields, selector: Option<&str>)` builds the tree for `None` and delegates to the WP03 matching function in `search.rs` for `Some(selector)`. Add `pub mod tree;` to `lib.rs` (one-line edit; note it).

### T017
Password handling in trees: password elements never get text detail; value redacted (unit-covered in WP02, re-assert in one tree test using an element built by hand if the mock cannot make one).

## Definition of Done

Tree listing is bounded by xa11y capture and our caps on the mock; `make quality-gate` passes. No unrequested dependency.

## Reviewer guidance

Check against the spec (`FR-005`), that no own selector or backend code was added back, that reads stay read only, and that tests ran on the mock without a display.
