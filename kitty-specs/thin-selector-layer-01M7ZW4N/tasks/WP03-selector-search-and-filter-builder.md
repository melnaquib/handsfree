---
work_package_id: WP03
title: Selector search through xa11y Locator; typed filter builder; own parser removed
dependencies:
- WP02
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-008
- FR-010
planning_base_branch: feat/thin-selector-layer
merge_target_branch: feat/thin-selector-layer
branch_strategy: Planning artifacts for this mission were generated on feat/thin-selector-layer. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/thin-selector-layer unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-thin-selector-layer-01M7ZW4N
base_commit: d65cc3826de566d1c305ac273f4d0fa84ec36111
created_at: '2026-11-21T20:32:31.482741+00:00'
subtasks:
- T010
- T011
- T012
- T013
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/search.rs
- crates/hf-driver-a11y/src/query.rs
- crates/hf-driver-a11y/tests/search.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/search.rs
- crates/hf-driver-a11y/src/query.rs
- crates/hf-driver-a11y/src/selector.rs
- crates/hf-driver-a11y/src/filter.rs
- crates/hf-driver-a11y/tests/search.rs
- crates/hf-driver-a11y/tests/selector.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 – Selector search through xa11y Locator; typed filter builder; own parser removed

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

Selector search through xa11y Locator; typed filter builder; own parser removed (FR-001, FR-002, FR-003, FR-008, FR-010). Searches equal xa11y's direct results on the mock; no own grammar code remains; `make quality-gate` passes.

## Subtasks

### T010
Test first `tests/search.rs` on the mock: (a) for each of these selectors the driver returns the same nodes (by role, name, order) as `Locator::new(provider, None, sel).elements()` called directly: `button`, `button[name="Back"]`, `[name^="Ba"]`, `[name*="ack"]`, `[name$="k"]`, `toolbar > button`, `window button`, `button, check_box`, `list_item:nth(2)`, `list > list_item:nth(1)`, `check_box[checked="on"]`, `button[enabled="false"]`, `*[name="Search"]`; (b) invalid selectors (`button[`, `:state(focused)`) give `A11yError::Selector` with xa11y's message; (c) `[text="x"]` matches nothing; (d) a search that matches more than the node cap is cut with `truncated`.

### T011
`search.rs`: `list_nodes(&str selector, limits, fields)` (bumps the generation; `Locator::new(provider, None, selector).elements()`; errors mapped via T002) and the selector branch of window-scoped search `list_window_nodes_matching(windows, selector, limits, fields)` (`Locator::new(provider, Some(window data), selector)` per window). Results are flat lists in document order; every match is registered in the id table and shaped with `shape.rs`; caps: node cap, byte cap (`Caps::MAX_BYTES` on the serialised size), `truncated` and `clamped` as before; `total_seen` = number of matches xa11y returned.

### T012
`query.rs`: optional typed filter builder `Query::role("button").name_eq("OK").attr("enabled","true").child(Query)...` that only produces a selector string (`to_string()`), choosing `"` or `'` quoting and returning an error for a value containing both quote kinds (xa11y has no escapes). Tests: builds `button[name="OK"]`; refuses both quotes; result string passed to `list_nodes` equals the hand-written one.

### T013
Delete `selector.rs`, `filter.rs`, `tests/selector.rs`; remove `BadSelector` and `SelectorError` from `error.rs` and their re-exports from `lib.rs` (one-line edits outside owned files; note them). Confirm with `rg "fn parse|Matcher|MatchNode" crates/hf-driver-a11y/src` that no grammar code is left.

## Definition of Done

Searches equal xa11y's direct results on the mock; no own grammar code remains; `make quality-gate` passes. No unrequested dependency.

## Reviewer guidance

Check against the spec (`FR-001, FR-002, FR-003, FR-008, FR-010`), that no own selector or backend code was added back, that reads stay read only, and that tests ran on the mock without a display.
