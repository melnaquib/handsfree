---
work_package_id: WP01
title: 'Foundation types: action, policy, approver, audit'
dependencies: []
requirement_refs:
- FR-007
- FR-008
- NFR-001
- NFR-002
- NFR-003
planning_base_branch: feat/driver-a11y-actions
merge_target_branch: feat/driver-a11y-actions
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-actions. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-actions unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-actions-01M7ZTG2
base_commit: c5a62a0d1d4d8f5e154baddc8fe914bec0ac460a
created_at: '2026-11-21T19:54:05.042280+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/action.rs
- crates/hf-driver-a11y/src/policy.rs
- crates/hf-driver-a11y/src/approve.rs
- crates/hf-driver-a11y/src/audit.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/action.rs
- crates/hf-driver-a11y/src/policy.rs
- crates/hf-driver-a11y/src/approve.rs
- crates/hf-driver-a11y/src/audit.rs
- crates/hf-driver-a11y/src/error.rs
- crates/hf-driver-a11y/src/lib.rs
role: implementer
tags: []
tracker_refs: []
---

# Work Package Prompt: WP01 – Foundation types: action, policy, approver, audit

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

The pure types of the action side, with no desktop access (FR-007, FR-008, NFR-001, NFR-002, NFR-003). `cargo test -p hf-driver-a11y` passes; default policy is ask for every kind; a scripted approver can grant, deny or time out; audit records never hold password text.

## Subtasks

### T001 – Action and result types (test first)
`action.rs`: `ActionKind{Focus,Invoke,SetValue,Click,Type,Launch,Open,Approve,Handoff,Checkpoint}`; `Action` enum as in `data-model.md` (each with optional `expect_window: Option<WindowId>`), `Action::kind()`; `Verified{True,False,Unverifiable,NotApplicable}`; `ActionResult{dispatched,verified,reason,pid}`. Derive `Debug, Clone, PartialEq, Eq`. Tests: kind mapping, result constructors.

### T002 – Policy (test first)
`policy.rs`: `Rule{Allow,Ask,Deny}`; `Policy` with `Policy::default()` returning `Ask` for every kind; builder `with(kind, rule)`; `Policy::rule(kind)`. Tests: default ask for all kinds (NFR-001); override works.

### T003 – Approver (test first)
`approve.rs`: `Request{kind,message}`, `Answer{Grant,Deny,TimedOut}`, `trait Approver: Send + Sync { fn ask(&self, request: &Request, timeout: Duration) -> Answer; }`, `NoApprover` (always `Deny`, for headless runs), `ScriptedApprover` (queue of answers, records requests). `pub const APPROVAL_TIMEOUT: Duration = 120 s`. Tests: scripted order, `NoApprover` denies.

### T004 – Audit and errors (test first)
`audit.rs`: `AuditRecord{run_id,kind,target,outcome,approval:Option<Answer>,text_len:Option<usize>}`, `trait AuditSink: Send + Sync { fn record(&self, r: AuditRecord); }`, `MemoryAudit`. `error.rs`: add `ActionError{Denied,NeedsApproval,TimedOut,Stale,Foreign,Unverified(String),Refused(String),Unsupported(&'static str),A11y(#[from] A11yError)}`. Tests: no field can hold typed text (only `text_len`).

### T005 – Exports
`lib.rs`: `pub mod` lines and re-exports for the new types. Test that the public API compiles from an external test file.

## Definition of Done

All tests pass; `make quality-gate` passes; nothing in this WP touches a backend.

## Activity Log

