---
work_package_id: WP04
title: Launch and open
dependencies:
- WP03
requirement_refs:
- FR-005
planning_base_branch: feat/driver-a11y-actions
merge_target_branch: feat/driver-a11y-actions
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-actions. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-actions unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-actions-01M7ZTG2
base_commit: c5a62a0d1d4d8f5e154baddc8fe914bec0ac460a
created_at: '2026-11-21T20:08:56.786744+00:00'
subtasks:
- T016
- T017
- T018
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/launch.rs
- crates/hf-driver-a11y/tests/launch.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/launch.rs
- crates/hf-driver-a11y/tests/launch.rs
- crates/hf-driver-a11y/Cargo.toml
role: implementer
tags: []
tracker_refs: []
---

# Work Package Prompt: WP04 – Launch and open

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/driver-a11y-actions`
- **Merge target branch**: `feat/driver-a11y-actions`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap`/`expect` outside test code. Library errors use `thiserror`.
- No new crate. Only `serde`, `serde_json`, `thiserror`, `opener` (all already in the workspace) and optional `xa11y =0.16.1`. No shell: never run `sh -c` or interpret a command line.
- Default deny; the model must never be able to grant an approval; password values are never echoed or logged.
- `make quality-gate` must pass. Real-desktop tests are `#[ignore]`d.
- A one-line edit outside `owned_files` (`lib.rs` `pub mod`, a match arm in `acting.rs`, workspace `Cargo.toml`) is allowed with a note in the Activity Log.
- Read first: `kitty-specs/driver-a11y-actions-01M7ZTG2/spec.md`, `plan.md`, `research.md`, `data-model.md`, and the existing crate under `crates/hf-driver-a11y/src/`.

## Objectives & Success Criteria

Launch an app and open a file or URL without a shell, always approval-gated by default (FR-005, C-002, C-003).

## Subtasks

> **Amendment (one driver).** The `Launcher` trait, `NoLauncher`, `FakeLauncher` and `StdLauncher` are removed. `launch.rs` is `check_name`, `check_launch`, `launch(program, args)` and `open(target)` over `std::process` and `opener`. Tests run harmless real programs (`true`, `touch`); `open` has an `#[ignore]`d real-desktop test. T016 and T017 become that file.

> **Amendment 2026-11-25 (final shape).** Steps are public plain functions `(target, args)` or `(target, args, Option<ctx>)`; the registration macros accept both. `launch` and `open` are ordinary steps; the inner helpers are crate-private. `run_sequence`, `ApprovalMode` and per-run id and plan grant exist in `hf-driver` and `A11yDriver`. Where this body says `ctx` first, `Launcher`, `ActingDriver` or a step signature with the context first, read the amendments above and the spec (FR-013, FR-016). Review fixes (read-back failure is unverified, fresh password state, approval text quotes each argument) are in `acting.rs`.

### T016 – Launcher trait and fake (test first)
`launch.rs`: `trait Launcher: Send + Sync { fn launch(&self, program:&str, args:&[String]) -> Result<u32, ActionError>; fn open(&self, target:&str) -> Result<(), ActionError>; }`, `FakeLauncher` recording calls. `ActingDriver` takes a `Box<dyn Launcher>`.

### T017 – `StdLauncher` (test first)
`launch`: `std::process::Command::new(program).args(args)` with null stdio, returns the pid; refuses an empty program; arguments are literal (test with arguments containing `; & | $()` and a harmless program that echoes nothing, or assert through the fake). `open`: `opener::open` (add `opener = { workspace = true }` to the crate `Cargo.toml`, a workspace dependency that already exists; note it in the Activity Log).

### T018 – Wire into `execute` (test first)
`Launch` and `Open` actions: policy default `Ask`; with `NoApprover` nothing starts; with a grant the launcher runs and the result carries the pid; audit records program name, not arguments. Tests in `tests/launch.rs`.

## Definition of Done

All tests pass; `make quality-gate` passes; no function runs a shell.

## Activity Log

