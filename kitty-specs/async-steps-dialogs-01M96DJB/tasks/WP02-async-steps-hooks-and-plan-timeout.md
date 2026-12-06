---
work_package_id: WP02
title: Async steps, hooks and plan timeout
dependencies:
- WP01
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-005
- FR-006
- FR-007
- FR-008
- FR-009
- FR-010
- FR-011
- FR-012
- NFR-001
- NFR-002
- NFR-003
planning_base_branch: feat/async-steps-dialogs
merge_target_branch: feat/async-steps-dialogs
branch_strategy: Planning artifacts for this mission were generated on feat/async-steps-dialogs. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/async-steps-dialogs unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-async-steps-dialogs-01M96DJB
base_commit: d99581532a685210ac918e48e1348c8fa5293e97
created_at: '2026-12-06T19:41:28.417195+00:00'
subtasks:
- T004
- T005
- T006
- T007
- T008
- T009
phase: Implementation
history:
- at: '2026-12-06T19:50:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/hf-driver/src/**
- crates/hf-driver/tests/**
- crates/hf-driver-a11y/Cargo.toml
- crates/hf-driver-a11y/src/**
- crates/hf-driver-a11y/tests/**
- crates/handsfree/src/gui.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Async steps, hooks and plan timeout

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/async-steps-dialogs`
- **Merge target branch**: `feat/async-steps-dialogs`

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new dependency. No `OrExpr`. Out of scope: moving approval to the middleware or Plan path; registering steps in the old `StepSet`.
- Read first: `kitty-specs/async-steps-dialogs-01M96DJB/spec.md`, `plan.md`, `research.md`.
- Step futures must be `Send`: no xa11y element or guard across an `.await`; resolve targets inside the `spawn_blocking` closure.

## Subtasks

### T004 – Tests first
`hf-driver`: `human` tests with async fake hooks (confirm/notify answers, not installed is false, `approve_plan` asks once with the timeout, a hook that never answers is `Denied` after the timeout via `tokio::time::pause`), `run_sequence` and `begin_plan` awaited.

### T005 – hf-driver
`DialogFuture`, `DialogFn = fn(String, String, Option<Duration>) -> DialogFuture`, async `confirm`, `notify`, `approve_plan(steps, calls, mode, timeout)`; `Driver::begin_plan` returns `impl Future + Send`; `run_sequence` async; remove `sync_block_on` and its tests. Update `sequence_tests.rs`, `human_tests.rs`, `tests/human_*.rs`.

### T006 – hf-driver-a11y
`blocking` helper in `driver.rs`; all steps in `steps.rs` become `async fn` (blocking bodies in the closure, input moved in, driver cloned); `user_confirm`/`user_notify` await the hooks; `begin_plan` passes `approval_timeout()`; `rt` feature in `Cargo.toml`.

### T007 – Callers and tests
Every call to a step, `begin_plan` or `run_sequence` is awaited; `#[tokio::test]`. New tests: a waiting `user_confirm` does not stop `window_info` (current-thread runtime); a panic in a blocking body is a `StepError`; an async step called through a pmcp server built from the driver (research.md follow-up); timeout of `begin_plan` with a never-answering hook is `Denied`.

### T008 – handsfree
`confirm_box` and `notify_box` return `DialogFuture` over `hf_gui::confirm_async` / `ask_async`; update the signature test.

### T009 – Gate
`cargo fmt`; clippy for `-p hf-driver -p hf-driver-a11y -p hf-driver-macros -p hf-gui -p handsfree -p hf-handeye-core --all-targets -- -D warnings`; `cargo test` for the same.

## Definition of Done

- All 18 steps async; no blocking call on a runtime worker; plan question times out as No; `sync_block_on` gone; gate passes.

## Reviewer guidance

- Check every step body in `steps.rs` for a blocking call outside `blocking`; check no `!Send` value crosses an await; check the timeout test does not sleep for real.

## Activity Log

- 2026-12-06T19:50:00Z – system – Prompt generated via /spec-kitty.tasks
