---
work_package_id: WP02
title: 'Acting driver: focus, invoke, click, set value, type, enforcement path'
dependencies:
- WP01
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-009
- FR-010
- FR-011
- NFR-004
planning_base_branch: feat/driver-a11y-actions
merge_target_branch: feat/driver-a11y-actions
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-actions. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-actions unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-actions-01M7ZTG2
base_commit: c5a62a0d1d4d8f5e154baddc8fe914bec0ac460a
created_at: '2026-11-21T19:58:11.083649+00:00'
subtasks:
- T006
- T007
- T008
- T009
- T010
- T011
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/actions_backend.rs
- crates/hf-driver-a11y/src/acting.rs
- crates/hf-driver-a11y/tests/actions.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/actions_backend.rs
- crates/hf-driver-a11y/src/acting.rs
- crates/hf-driver-a11y/src/fake.rs
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/actions.rs
role: implementer
tags: []
tracker_refs: []
---

# Work Package Prompt: WP02 – Acting driver: focus, invoke, click, set value, type, enforcement path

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

The core: one enforcement path and the four basic actions (FR-001 to FR-004, FR-007 to FR-011, SC-001 to SC-003). `cargo test -p hf-driver-a11y` passes; stale and foreign ids send nothing; policy that needs approval with a denying approver sends nothing.


> **Amendment (thin xa11y layer, after hf-y0w.8).** T006 and T007 describe a first design (an `A11yActions` trait and a fake backend) that no longer exists. Read them as: `ActingDriver` owns an `A11yDriver` over an xa11y `Provider` and acts on the element behind each id; tests use xa11y's mock provider plus the write-through helper `tests/common/mod.rs`; foreign ids are found by walking parents to the expected window. `actions_backend.rs` and `fake.rs` are not created. See spec FR-001, FR-011, FR-012 and the amendment note in the spec.

## Subtasks

> **Amendment 2026-11-25 (final shape).** Steps are public plain functions `(target, args)` or `(target, args, Option<ctx>)`; the registration macros accept both. `launch` and `open` are ordinary steps; the inner helpers are crate-private. `run_sequence`, `ApprovalMode` and per-run id and plan grant exist in `hf-driver` and `A11yDriver`. Where this body says `ctx` first, `Launcher`, `ActingDriver` or a step signature with the context first, read the amendments above and the spec (FR-013, FR-016). Review fixes (read-back failure is unverified, fresh password state, approval text quotes each argument) are in `acting.rs`.

### T006 – Action trait (test first)
`actions_backend.rs`: `trait A11yActions: A11yBackend` with `focus_window(&str)`, `focus_node(&str)`, `invoke(&str, name:&str)`, `set_value(&str, &str)`, `type_text(Option<&str>, &str)`, `owner_window(&str) -> Result<String, A11yError>`; each returns `Result<(), A11yError>`; unsupported ones return `Unsupported`. Read callers keep holding `&dyn A11yBackend`.

### T007 – Fake backend actions (test first)
`fake.rs`: implement `A11yActions` for `FakeBackend`: focus moves the focused flag, set value/type change node value (text appended at end), invoke records action names, `owner_window` from the tree, switches to inject failures (`fail_next`, `ignore_set_value` for readback mismatch, `no_focus` for unverifiable focus), and a log of every call so tests can assert "nothing was sent". `driver.rs`: make the id check public (`check_id`).

> **Amendment (one driver).** There is no `ActingDriver` type any more: `execute` and the acting setup (policy, approver, audit, run id) are methods and state of `A11yDriver` (`A11yDriver::acting(...)`, `system_acting(...)`; `new(provider)` stays read-capable and refuses every action). The act steps register with `step_act!` (WP05, FR-013..FR-016). Read T008's `ActingDriver` as `A11yDriver`.

### T008 – `ActingDriver::execute` skeleton (test first)
`acting.rs`: `ActingDriver<B: A11yActions>{driver: A11yDriver<B>, policy, approver: Box<dyn Approver>, audit: Box<dyn AuditSink>, run_id}`; `execute(&self, Action) -> Result<ActionResult, ActionError>` is the only public mutating entry. Pipeline: validate (ids stale via generation; foreign via `owner_window` when `expect_window` set; text cap 4096) → policy (`Deny` refuses; `Ask` asks the approver; `Allow` skips) → act → verify → audit (always, also for refusals). Tests: refusal and audit for each stage.

### T009 – Focus, invoke, click (test first)
Focus by window or node id; verify by reading focus back, `Verified::Unverifiable` if the backend cannot say. Click prefers the node's first of `press|click|toggle|activate` accessibility actions; with none, `Refused("no accessible action; pointer input is not available")` (mouse is hf-vfj.4). Actions that need focus send nothing when focus is unverifiable. Tests with the fake.

### T010 – Set value and typing (test first)
Set value: dispatch, read value back; mismatch gives `Verified::False`; password gives `Unverifiable` and the value is never in the result, reason or audit. Typing: cap 4096 characters, password needs approval even if policy says `Allow`, readback when possible, audit records `text_len` only. Tests: editable, password, over-cap, non-editable.

### T011 – Safety tests (SC-002, SC-003)
`tests/actions.rs`: for each action kind this WP implements (focus, invoke, click, set value, type; launch, open and approval steps are covered in WP03 and WP04), a stale id, a foreign id, a policy needing approval with `NoApprover` and with `ScriptedApprover(Deny)` all result in zero backend calls (check the fake's call log) and one audit record.

## Definition of Done

All tests pass; `make quality-gate` passes; `execute` is the only public mutating entry.

## Activity Log

