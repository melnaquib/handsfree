---
work_package_id: WP01
title: 'Foundation: xa11y dependency, errors, driver skeleton, id table, windows'
dependencies: []
requirement_refs:
- FR-004
- FR-006
- FR-010
planning_base_branch: feat/thin-selector-layer
merge_target_branch: feat/thin-selector-layer
branch_strategy: Planning artifacts for this mission were generated on feat/thin-selector-layer. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/thin-selector-layer unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-thin-selector-layer-01M7ZW4N
base_commit: d65cc3826de566d1c305ac273f4d0fa84ec36111
created_at: '2026-11-21T20:24:16.996001+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/tests/windows.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/Cargo.toml
- crates/hf-driver-a11y/src/lib.rs
- crates/hf-driver-a11y/src/error.rs
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/src/backend.rs
- crates/hf-driver-a11y/src/fake.rs
- crates/hf-driver-a11y/src/xa11y_backend.rs
- crates/hf-driver-a11y/tests/read.rs
- crates/hf-driver-a11y/tests/limits.rs
- crates/hf-driver-a11y/tests/xa11y_real.rs
- crates/hf-driver-a11y/tests/windows.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 – Foundation: xa11y dependency, errors, driver skeleton, id table, windows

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

Foundation: xa11y dependency, errors, driver skeleton, id table, windows (FR-004, FR-006, FR-010). `cargo test -p hf-driver-a11y` passes on the mock provider; the backend trait, fake and xa11y backend are gone; `make quality-gate` passes.

## Subtasks

### T001
Cargo: xa11y becomes a normal dependency (exact pin `=0.16.1`, default features off if possible; check `cargo tree`), dev-dependency `xa11y` with feature `test-support`; remove the `xa11y` feature and the `xa11y_backend` module.

### T002
Errors (test first): add `A11yError::Selector(String)` carrying xa11y's message, and a `From<xa11y::Error>` mapping (PermissionDenied and AccessibilityNotEnabled to `Unavailable`, ElementStale to `UnknownId`, others to `Backend`; `SelectorInvalid`-like parse errors to `Selector`; look at the real variants in `xa11y-core-0.16.1/src/error.rs`). KEEP `BadSelector(SelectorError)` and `SelectorError` for now: the old `selector.rs` still compiles until WP03 deletes it.

### T003
Rewrite `driver.rs`: `A11yDriver { provider: Arc<dyn Provider>, state: Mutex<State> }`, `State { generation, next, elements: HashMap<String, Element> }`; `A11yDriver::new(provider)`, `A11yDriver::system()` (xa11y::provider(), error mapped); `generation()`, private `bump()` (new generation, clears the table), `register(generation, Element) -> handle`, `lookup(id) -> Result<Element>` that returns `StaleId` for an older generation and `UnknownId` for a missing handle. Mutex poison is recovered with `unwrap_or_else(|e| e.into_inner())`.

### T004
`list_windows()` (bumps the generation) via `App::list_with(provider)` and `app.windows()` (an app that fails to list windows is skipped); `WindowInfo` from the window `ElementData` (title from name, app from the app's name, pid from window or app, bounds from `Rect`, `focused` = focused or active, `state` = minimized/maximized/fullscreen/empty). `window_infos(ids)` one result per id: stale/unknown errors, `check_alive()`, info as captured at listing.

### T005
Delete `backend.rs`, `fake.rs`, `xa11y_backend.rs`, and the tests `tests/read.rs`, `tests/limits.rs`, `tests/xa11y_real.rs` (rewritten in later WPs); update `lib.rs` (remove the deleted modules and re-exports `A11yBackend`, `RawNode`, `RawWindow`, `FakeBackend`; keep `Selector`, `Matcher`, `parse_selector`, `MatchNode`, `NO_ATTRS` until WP03). Add `tests/windows.rs` on `xa11y::mock::build_provider()`: lists windows, info by id, stale id after a second listing, unknown id.

## Definition of Done

`cargo test -p hf-driver-a11y` passes on the mock provider; the backend trait, fake and xa11y backend are gone; `make quality-gate` passes. No unrequested dependency.

## Reviewer guidance

Check against the spec (`FR-004, FR-006, FR-010`), that no own selector or backend code was added back, that reads stay read only, and that tests ran on the mock without a display.
