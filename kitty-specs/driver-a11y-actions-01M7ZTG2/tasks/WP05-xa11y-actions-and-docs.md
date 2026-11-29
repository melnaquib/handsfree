---
work_package_id: WP05
title: xa11y action backend and docs
dependencies:
- WP04
requirement_refs:
- FR-012
- FR-013
- FR-014
- FR-015
- FR-016
- NFR-005
planning_base_branch: feat/driver-a11y-actions
merge_target_branch: feat/driver-a11y-actions
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-actions. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-actions unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-actions-01M7ZTG2
base_commit: c5a62a0d1d4d8f5e154baddc8fe914bec0ac460a
created_at: '2026-11-21T20:12:45.542659+00:00'
subtasks:
- T019
- T020
- T021
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/tests/xa11y_actions.rs
- crates/hf-driver-a11y/src/steps.rs
- crates/hf-driver-a11y/tests/steps.rs
- crates/hf-driver/Cargo.toml
- crates/hf-driver/src/lib.rs
- crates/hf-driver/src/steps.rs
- crates/hf-driver/src/error.rs
- docs/drivers/README.md
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/xa11y_backend.rs
- crates/hf-driver-a11y/src/steps.rs
- crates/hf-driver-a11y/tests/steps.rs
- crates/hf-driver-a11y/tests/xa11y_actions.rs
- crates/hf-driver/**
- docs/drivers/README.md
- docs/architecture.md
- docs/README.md
- docs/drivers/a11y/README.md
- docs/help/README.md
role: implementer
tags: []
tracker_refs: []
---

# Work Package Prompt: WP05 – xa11y action backend and docs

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

Actions on a real desktop through xa11y's provider, plus the docs (FR-012, C-005).


> **Amendment (thin xa11y layer, after hf-y0w.8).** There is no `xa11y` feature and no `Xa11yBackend`: actions run on xa11y elements directly (done in WP02). T019 becomes `ActingDriver::system` (the acting driver on the real platform provider); T020 and T021 stand. `xa11y_backend.rs` is not created. See spec FR-012.

> **Amendment (one driver, `hf-driver`).** WP05 also delivers FR-013 to FR-016: the new crate `hf-driver` (steps as plain functions, `step_read!` and `step_act!`, `StepSet`, `DriverCaps`, `Driver` trait with discovery defaults and `start_run`, `DriverRunContext`), and `crates/hf-driver-a11y/src/steps.rs` registering the a11y read steps (`window_info`, `node_info`, `tree`) and act steps (`focus`, `invoke`, `click`, `set_value`, `type_text`, `launch`, `open`, `approve`, `handoff`, `checkpoint`). `ActingDriver` is gone: `A11yDriver` is the one driver. Docs: `docs/drivers/README.md` (hf-driver) and `docs/drivers/a11y/README.md`. No new subtask ids: this is recorded under T019 and T021.

## Subtasks

> **Amendment 2026-11-25 (final shape).** Steps are public plain functions `(target, args)` or `(target, args, Option<ctx>)`; the registration macros accept both. `launch` and `open` are ordinary steps; the inner helpers are crate-private. `run_sequence`, `ApprovalMode` and per-run id and plan grant exist in `hf-driver` and `A11yDriver`. Where this body says `ctx` first, `Launcher`, `ActingDriver` or a step signature with the context first, read the amendments above and the spec (FR-013, FR-016). Review fixes (read-back failure is unverified, fresh password state, approval text quotes each argument) are in `acting.rs`.

### T019 – xa11y actions (test first where possible)
`xa11y_backend.rs`: implement `A11yActions` for `Xa11yBackend`: `focus_*` → `Element::focus`, `invoke` → `press`/`toggle`/`select`/`perform_action(name)`, `set_value` → `set_value`, `type_text` → element `type_text`, `owner_window` from a map filled when handles are issued (store the window handle with each node handle). Errors map as in the read side; missing support is `Unsupported`. No pointer input.

### T020 – Real-desktop tests, ignored
`tests/xa11y_actions.rs`: `#[ignore]` tests (read-only-safe ones first: focus a window, list; action tests documented for the test machine). They must not run in the gate.

### T021 – Docs
`docs/drivers/a11y/README.md`: Actions section (what is supported now: focus, invoke, click via a11y action, set value, type, launch, open, approval steps; not yet: mouse, key, scroll), the one enforcement path, `dispatched` versus `verified`, policy default ask, approver, audit. `docs/help/README.md`: short note that action tools arrive with the MCP epic. Run `make quality-gate`.

## Definition of Done

`make quality-gate` passes; the ignored real-desktop tests pass with `DISPLAY=:0`; docs updated.

## Activity Log

