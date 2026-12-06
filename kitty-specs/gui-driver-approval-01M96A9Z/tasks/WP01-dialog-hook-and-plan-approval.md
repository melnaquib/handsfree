---
work_package_id: WP01
title: Dialog hook and plan approval in hf-driver
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
planning_base_branch: feat/gui-driver-approval
merge_target_branch: feat/gui-driver-approval
branch_strategy: Planning artifacts for this mission were generated on feat/gui-driver-approval. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-driver-approval unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-driver-approval-01M96A9Z
base_commit: 4bc4616e9f04c807b82c798ecafb75e7b81be7c7
created_at: '2026-12-06T18:42:52.391970+00:00'
subtasks:
- T001
- T002
- T003
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver/src/
create_intent:
- crates/hf-driver/src/human.rs
- crates/hf-driver/src/human_tests.rs
- crates/hf-driver/tests/human_denied.rs
- crates/hf-driver/tests/human_installed.rs
execution_mode: code_change
owned_files:
- crates/hf-driver/src/human.rs
- crates/hf-driver/src/human_tests.rs
- crates/hf-driver/src/error.rs
- crates/hf-driver/src/lib.rs
- crates/hf-driver/tests/human_denied.rs
- crates/hf-driver/tests/human_installed.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 - Dialog hook and plan approval

## Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile in the frontmatter (`implementer-ivan`, role `implementer`, tool `claude`).

## Branch Strategy

- **Strategy**: single_branch. Planning base and merge target: `feat/gui-driver-approval`.

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new dependency, no `OrExpr`, no struct or trait for the hook (docs/tech-stack/gui.md).
- Read first: `kitty-specs/gui-driver-approval-01M96A9Z/spec.md`, `plan.md`, `crates/hf-driver/src/sequence.rs`, `crates/hf-driver/src/step_set.rs`, `crates/hf-driver/src/error.rs`.
- `cargo fmt`, `cargo clippy -p hf-driver --all-targets -- -D warnings`, `cargo test -p hf-driver` must pass. Every new public item is documented.
- Commit with targeted staging and the repo attribution lines.

## Objective

`hf_driver::human` exists with `DialogFn`, `install`, `confirm`, `notify`, `approve_plan`; `StepError::Denied(String)` exists.

## Subtasks

### T001 Failing tests first
- `tests/human_denied.rs` (own process, nothing installed): `confirm(..)` and `notify(..)` are `false`; `approve_plan` with a mode other than `none` and an act step is `Err(StepError::Denied(_))`.
- `tests/human_installed.rs` (own process): `install(fake_confirm, fake_notify)` is `true`; a second `install` is `false` and the first stays; `confirm`/`notify` return what the fakes return and pass title, message and timeout through; fakes record calls in `static` atomics or a `Mutex<Vec<String>>`. `approve_plan`: mode `none` asks nothing; only read steps asks nothing; an act step asks exactly once; a fake answering `false` is `Denied`; the question text contains step names in order and no argument value (give a call with `args: {"text": "hunter2"}` and check the recorded question lacks `hunter2`). Use a small `StepSet<()>` with one read and one act step (see `sequence_tests.rs`).
- `human_tests.rs` (inline `#[path]` module): `plan_text` unit test.

### T002 Error and hook
- Add `StepError::Denied(String)` with `#[error("denied: {0}")]`. The pmcp conversion stays `internal` through its wildcard arm.
- `human.rs`: `pub type DialogFn = fn(&str, &str, Option<Duration>) -> bool;` a private `static HOOK: OnceLock<(DialogFn, DialogFn)>`; `install`, `confirm`, `notify` as in plan.md. Doc the default-deny rule and that the functions block.
- `lib.rs`: `pub mod human;` (keep edits to one line).

### T003 approve_plan
- `pub fn approve_plan<R>(steps: &StepSet<R>, calls: &[Call], mode: ApprovalMode) -> Result<(), StepError>`: `Ok(())` when `mode == ApprovalMode::None` or no call resolves to `StepKind::Act` (discovery calls and unknown names count as not act). Otherwise `confirm("handsfree: approve plan", &plan_text(calls), None)`; false is `Err(StepError::Denied("the plan was not approved".into()))`.
- `fn plan_text(calls: &[Call]) -> String`: "Run these N steps in order?" then one numbered line per call with only `call.step`.

## Definition of Done
All tests pass, clippy clean, docs on every public item, no dependency changes.

## Reviewer guidance
Check default deny in every path, that no argument or target reaches the question text, that `hf-driver/Cargo.toml` is unchanged.
