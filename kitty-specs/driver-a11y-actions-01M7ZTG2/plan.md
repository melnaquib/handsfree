# Implementation Plan: Driver a11y: actions

**Branch**: `feat/driver-a11y-actions` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/driver-a11y-actions-01M7ZTG2/spec.md`

Branch contract: current branch `feat/driver-a11y-actions`; planning base `feat/driver-a11y-actions` (cut from `feat/driver-a11y-read`); final merge target `feat/driver-a11y-actions` (the owner merges that branch on afterwards); the branch is cut from `feat/driver-a11y-read`, where epic 3 is merged.

## Summary

Extend the crate `hf-driver-a11y` with the action side. There is no action trait of our own: `ActingDriver` holds an `A11yDriver` over an xa11y `Provider` and acts on the xa11y element behind each id (focus, activate, press, toggle, perform a named action, set value, type text). The read driver cannot reach a mutating call (its provider accessor is crate-private). `ActingDriver` exposes one entry point, `execute(Action) -> ActionResult`, which is the single enforcement path: validate (ids, caps) → policy (allow/ask/deny, default ask) → approval through the `Approver` trait → act → verify by readback → audit record. Approve, handoff and checkpoint are actions that go straight to the approver. `Launcher` starts programs without a shell (`std::process::Command`) and opens files and URLs through `opener`. xa11y's mock provider (with a small write-through helper in `tests/common/mod.rs`), a scripted approver and an in-memory audit sink make all behaviour testable in `make quality-gate`. In the `handsfree` crate an adapter implements `Approver` on the existing `ApprovalRequester` (hf-kkz.6); the egui dialog is unchanged. `ActingDriver::system` builds the driver on the real platform provider (AT-SPI2 on Linux).

Key decisions in [research.md](research.md): R1 acting apart from reading (crate-private provider), R2 one enforcement path, R3 foreign-id check by walking parents to the expected window, R4 approver trait keeps `handsfree`/egui out of the driver, R5 no shell and how launch works, R6 verification and password rules.

## Technical Context

**Language/Version**: Rust 1.100.0 (pinned in `rust-toolchain.toml`), edition from the workspace
**Primary Dependencies**: existing: `serde`, `serde_json`, `thiserror`, `xa11y =0.16.1` (a normal dependency); `opener` (already a workspace dependency) for files and URLs. No new crate.
**Storage**: N/A (audit goes to a sink trait; in-memory sink for tests)
**Testing**: `cargo test` with xa11y's mock provider, scripted approver, memory audit; real-desktop tests `#[ignore]` (test machine only); gate = `make quality-gate`
**Target Platform**: Linux first through xa11y; Mac and Windows follow through the same xa11y `Provider`
**Project Type**: single workspace; extends `crates/hf-driver-a11y`, one small adapter in `crates/handsfree`
**Performance Goals**: none set (charter)
**Constraints**: no unwrap/expect in non-test code; default deny; no shell; no self-approval; the driver crate does not depend on `handsfree` or egui
**Scale/Scope**: about 1000 lines plus tests

## Charter Check

*GATE: passed before research; re-checked after design.*

| Rule | Status |
|---|---|
| Spec first, types, failing test, code | Tasks start with types, each WP starts with its test. |
| `make quality-gate` passes; UI tests excluded | Mock provider only in the gate; real-desktop tests ignored. |
| No unwrap/expect in non-test code | Errors are values (`A11yError`, `ActionError`). |
| New crate or dependency needs the owner | None added; `opener` already a workspace dependency (decision recorded in spec C-002). |
| Default deny; approval path the model cannot self-approve | NFR-001, NFR-002; policy default is ask; only the `Approver` answer grants. |
| Every executed op audited, data minimised, run id | NFR-003; one audit record per action. |
| One enforcement path | `ActingDriver::execute`; no other public mutating entry. |
| Docs with the change | `docs/drivers/a11y/README.md`, `docs/help/README.md` (C-005). |
| ADR conflicts | None; ADR 0006 (one enforcement path) is followed. |

## Project Structure

### Documentation (this mission)

```
kitty-specs/driver-a11y-actions-01M7ZTG2/
├── plan.md  research.md  data-model.md  quickstart.md
├── checklists/requirements.md  decisions/
└── tasks.md   # created by /spec-kitty.tasks
```

### Source Code (repository root)

```
crates/hf-driver-a11y/
├── src/
│   ├── action.rs       # Action, ActionKind, ActionResult, Verified
│   ├── policy.rs       # Rule (allow/ask/deny), Policy (default ask)
│   ├── approve.rs      # Approver trait, Request, Answer, ScriptedApprover
│   ├── audit.rs        # AuditRecord, AuditSink, MemoryAudit
│   ├── acting.rs       # ActingDriver::execute: the one enforcement path
│   └── launch.rs       # Launcher trait, StdLauncher, FakeLauncher
└── tests/actions.rs  approvals.rs  launch.rs  xa11y_actions.rs (ignored)  common/mod.rs (mock write-through)
crates/handsfree/src/approval_bridge.rs   # Approver on ApprovalRequester
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | Types: Action, ActionResult, Policy, Approver, Audit, errors | FR-007, FR-008 | Foundation; no desktop access. |
| IC-02 | `ActingDriver` over the xa11y provider, `ActingDriver::execute` for focus, invoke, set value, click, type; stale/foreign ids; password rules; audit | FR-001..004, 007..011 | Core; needs IC-01. |
| IC-03 | Approve/handoff/checkpoint ops; policy approval without op; adapter in `handsfree` | FR-006 | Needs IC-02. |
| IC-04 | Launch and open | FR-005 | Needs IC-02. |
| IC-05 | Real-desktop actions (`ActingDriver::system`) and ignored tests; docs and help | FR-012, C-005 | Needs IC-02. |

## Risks

- **Focus verification on Wayland** may be unverifiable: report `Verified::Unverifiable` and refuse actions that require focus, never guess (R6).
- **`lib.rs` is shared** by several work packages: only module lines are added; guard warnings are noted in the review.
- **xa11y behaviour on this machine** is untested for actions; real-desktop tests are `#[ignore]`d.

## Engineering Alignment

Confirmed from the spec and the owner's earlier decisions: crate name `hf-driver-a11y`, selector grammar of xa11y, one enforcement path, human-only approval. Defaults applied without asking: launch mechanism, 120 s approval timeout, mouse/key/scroll out of scope (spec decisions, deferred markers).
