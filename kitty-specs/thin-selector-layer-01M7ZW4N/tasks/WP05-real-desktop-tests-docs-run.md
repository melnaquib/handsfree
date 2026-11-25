---
work_package_id: WP05
title: Real-desktop ignored tests, docs, run on this machine
dependencies:
- WP04
requirement_refs:
- FR-009
planning_base_branch: feat/thin-selector-layer
merge_target_branch: feat/thin-selector-layer
branch_strategy: Planning artifacts for this mission were generated on feat/thin-selector-layer. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/thin-selector-layer unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-thin-selector-layer-01M7ZW4N
base_commit: d65cc3826de566d1c305ac273f4d0fa84ec36111
created_at: '2026-11-21T20:40:23.761103+00:00'
subtasks:
- T018
- T019
- T020
- T021
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/tests/desktop_read.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/tests/desktop_read.rs
- docs/drivers/a11y/README.md
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP05 – Real-desktop ignored tests, docs, run on this machine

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

Real-desktop ignored tests, docs, run on this machine (FR-009). Ignored tests exist and were run read-only with DISPLAY=:0 (result reported); docs updated; size within NFR-001; `make quality-gate` passes.

## Subtasks

### T018
`tests/desktop_read.rs` (new; replaces the deleted `xa11y_real.rs`; no cfg feature gate): `#[ignore = "drives the real desktop; remote test machine only"]` tests, read only: list windows, list a tree of the first window, search `window`, search `button`. No click, type or focus calls.

### T019
Run them here: `export DISPLAY=:0` first, then `cargo test -p hf-driver-a11y -- --ignored`. Report pass/fail honestly with the output; if AT-SPI is unavailable, say so and do not fake a pass.

### T020
Docs: update `docs/drivers/a11y/README.md` (thin layer over xa11y: selectors are xa11y's, `text` not selectable, differences list removed, `:nth` per segment now native, errors from xa11y, node info is a snapshot plus liveness check) and `docs/help/README.md` (one short note).

### T021
Size check: `wc -l crates/hf-driver-a11y/src/*.rs` non-test lines (exclude `#[cfg(test)]` modules) at most 1000 (NFR-001); list the number in the Activity Log; check NFR-003: `rg "\.(press|focus|toggle|select|set_value|type_text|perform_action|activate|close)\(" crates/hf-driver-a11y/src` finds nothing; `make quality-gate` passes.

## Definition of Done

Ignored tests exist and were run read-only with DISPLAY=:0 (result reported); docs updated; size within NFR-001; `make quality-gate` passes. No unrequested dependency.

## Reviewer guidance

Check against the spec (`FR-009`), that no own selector or backend code was added back, that reads stay read only, and that tests ran on the mock without a display.
