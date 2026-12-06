---
work_package_id: WP01
title: Async dialogs in hf-gui
dependencies: []
requirement_refs:
- FR-004
- FR-012
- NFR-001
- NFR-002
planning_base_branch: feat/async-steps-dialogs
merge_target_branch: feat/async-steps-dialogs
branch_strategy: Planning artifacts for this mission were generated on feat/async-steps-dialogs. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/async-steps-dialogs unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-async-steps-dialogs-01M96DJB
base_commit: d99581532a685210ac918e48e1348c8fa5293e97
created_at: '2026-12-06T19:38:26.620941+00:00'
subtasks:
- T001
- T002
- T003
phase: Implementation
history:
- at: '2026-12-06T19:50:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-gui/
create_intent:
- crates/hf-gui/src/dialog_async_tests.rs
execution_mode: code_change
model: ''
owned_files:
- crates/hf-gui/Cargo.toml
- crates/hf-gui/src/dialog.rs
- crates/hf-gui/src/dialog_async_tests.rs
- crates/hf-gui/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Async dialogs in hf-gui

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/async-steps-dialogs`
- **Merge target branch**: `feat/async-steps-dialogs`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new crate; `tokio` only with `sync` and `time`. No `OrExpr`.
- Read first: `kitty-specs/async-steps-dialogs-01M96DJB/spec.md` and `plan.md`.
- Another branch edits the file dialogs in `dialog.rs`: keep the diff to the new async functions, placed right after `confirm`, with their own test module `dialog_async_tests.rs`.

## Subtasks

### T001 – Tests first
`dialog_async_tests.rs`: `wait_async` returns the closure's value with and without a timeout; `None` on timeout (use `tokio::test(start_paused = true)` or a short real timeout); `None` when the closure panics; a late answer after the timeout does not panic; `ask_async` and `confirm_async` coerce to their documented function types.

### T002 – Functions
Add `tokio = { workspace = true, features = ["sync", "time"] }` (check the workspace feature syntax) to `hf-gui`. Add private `wait_async`, public `ask_async` and `confirm_async` as in plan.md, documented (needs a tokio runtime; a timed-out box stays on screen; real boxes are untested). Re-export on its own `pub use dialog::{ask_async, confirm_async};` line in `lib.rs`.

### T003 – Gate
`cargo fmt`; `cargo clippy -p hf-gui --all-targets -- -D warnings`; `cargo test -p hf-gui`.

## Definition of Done

- Both functions public, documented, tested as far as possible; gate passes; existing `ask`/`confirm` untouched.

## Reviewer guidance

- Diff in `dialog.rs` is additions only. No test opens a dialog. Docs say the boxes are unverified on a desktop.

## Activity Log

- 2026-12-06T19:50:00Z – system – Prompt generated via /spec-kitty.tasks
