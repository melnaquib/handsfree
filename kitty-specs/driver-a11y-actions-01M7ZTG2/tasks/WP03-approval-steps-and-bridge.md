---
work_package_id: WP03
title: Approval steps and the handsfree approver bridge
dependencies:
- WP02
requirement_refs:
- FR-006
- NFR-004
planning_base_branch: feat/driver-a11y-actions
merge_target_branch: feat/driver-a11y-actions
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-actions. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-actions unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-actions-01M7ZTG2
base_commit: c5a62a0d1d4d8f5e154baddc8fe914bec0ac460a
created_at: '2026-11-21T20:03:45.880686+00:00'
subtasks:
- T012
- T013
- T014
- T015
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/approval_ops.rs
- crates/hf-driver-a11y/tests/approvals.rs
- crates/handsfree/src/approval_bridge.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/approval_ops.rs
- crates/hf-driver-a11y/tests/approvals.rs
- crates/handsfree/src/approval_bridge.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/Cargo.toml
role: implementer
tags: []
tracker_refs: []
---

# Work Package Prompt: WP03 – Approval steps and the handsfree approver bridge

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

Approve, handoff and checkpoint steps, policy approvals without the step, and the bridge to the human dialog from hf-kkz.6 (FR-006, NFR-002, SC-003).

## Subtasks

### T012 – Approval steps (test first)
`approval_ops.rs`: `Action::Approve{message}`, `Handoff{message}`, `Checkpoint{message}` map to `ApprovalKind`-like `Request` kinds and go to the approver in `execute` (match arm in `acting.rs`, note it). The result is `dispatched: true, verified: True` only on `Answer::Grant`; `Deny` and `TimedOut` return `ActionError::Denied`/`TimedOut` and stop the run. No parameter, field or message content can make the answer a grant. Tests with `ScriptedApprover`.

### T013 – Policy approval without the step (test first)
A type-into-password or launch call with policy `Ask` asks the approver even though the model never called an approve step. Tests in `tests/approvals.rs`.

### T014 – Timeout and headless
The approver is asked with `APPROVAL_TIMEOUT` (120 s); `TimedOut` counts as denied. `NoApprover` (headless) denies. Tests use a fake approver returning `TimedOut`.

### T015 – Bridge in `handsfree`
`crates/handsfree/src/approval_bridge.rs`: `struct RequesterApprover(ApprovalRequester)` implementing `Approver::ask` with `request(kind, message)` then `wait_timeout`; map `Decision::Approved` to `Grant` and `Decision::Denied` to `Deny` (the existing `Decision` has no timed-out value: a timeout in `wait_timeout` is already a denial, so the bridge never returns `TimedOut`; documented). Policy-driven requests (typing into a password field, launch, open) use `ApprovalKind::Approve` with a descriptive message; the steps map to `Approve`, `Handoff`, `Checkpoint`. Add `hf-driver-a11y = { path = "../hf-driver-a11y" }` to `crates/handsfree/Cargo.toml` (workspace-internal path dependency, like `hf-handeye-core`) and `pub mod approval_bridge` to `lib.rs`. Test with the existing in-process `channel()`: grant, deny and timeout. The egui dialog is not changed.

## Definition of Done

All tests pass; `make quality-gate` passes; no code path grants from model input.

## Activity Log

