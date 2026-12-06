# Implementation Plan: Driver approval through the GUI

**Branch**: `feat/gui-driver-approval` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-driver-approval-01M96A9Z/spec.md`

Branch contract: current branch `feat/gui-driver-approval`; planning base `feat/gui-driver-approval`; final merge target `feat/gui-driver-approval` (the owner merges into `main` locally). `branch_matches_target` is true.

## Summary

Add `hf_driver::human`, a small module of plain functions: `install(confirm, notify)`, `confirm`, `notify` and `approve_plan`. The two installed functions are plain `fn` pointers held in a `OnceLock`; nothing is a struct or a trait. With nothing installed both answer `false`. `approve_plan` asks once when the mode is not `none` and the plan has an act step, and returns the new `StepError::Denied` on No. The accessibility driver's `begin_plan` calls it, and its `user_confirm` and `user_notify` steps call `confirm` and `notify`. The `handsfree` crate installs `hf_gui::confirm` and `hf_gui::ask` wrappers in `EguiGui::start`. The help page and the driver docs are updated.

## Technical Context

**Language/Version**: Rust 1.100.0 (workspace toolchain)
**Primary Dependencies**: none new; `handsfree` gets a path dependency on the workspace crate `hf-driver` (no third-party crate)
**Storage**: N/A (one process-wide `OnceLock`)
**Testing**: `cargo test` of `hf-driver`, `hf-driver-a11y`, `handsfree`; fake dialog functions; the hook state is process-wide, so each state (nothing installed, installed) is its own integration-test file (own process); no test opens a real box
**Target Platform**: Linux first; the dialogs are rfd's, so the other platforms follow hf-gui
**Project Type**: single Rust workspace
**Performance Goals**: N/A
**Constraints**: no `hf-gui` or `rfd` dependency in `hf-driver` and `hf-driver-a11y`; no `OrExpr`; steps stay synchronous (a dialog blocks the caller)
**Scale/Scope**: about 150 lines of code plus tests and docs

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | None added (path dependency on an own crate only) |
| Safety, default deny | Nothing installed, No, closed box and timeout all deny; the model cannot answer |
| No secrets in logs | The plan question lists step names only |
| Tests first | WP01 writes the failing tests before the code |
| Docs with change | help/README.md, docs/drivers/README.md, docs/drivers/a11y/README.md |
| GUI principles (plain functions) | Honoured: fn pointers, no struct, no trait |

## Design

- `hf_driver::human` (new file `human.rs`, tests in `human_tests.rs` for unit parts and `tests/human_*.rs` for the process-wide state):
  - `pub type DialogFn = fn(title: &str, message: &str, timeout: Option<Duration>) -> bool;` one type for both functions.
  - `pub fn install(confirm: DialogFn, notify: DialogFn) -> bool`: true when installed, false when something was installed before (the first stays).
  - `pub fn confirm(title, message, timeout) -> bool` and `pub fn notify(...) -> bool`: the installed function, or `false`.
  - `pub fn approve_plan<R>(steps: &StepSet<R>, calls: &[Call], mode: ApprovalMode) -> Result<(), StepError>`: `Ok` for mode `none` or no act step among the calls (`StepSet::find` gives `StepKind`); otherwise the question text from step names (`plan_text`, a private function with its own unit test) goes to `confirm` with no timeout; false gives `Denied`.
- `StepError::Denied(String)`: "denied: ..." message; maps to an internal pmcp error like the others.
- a11y: `begin_plan` calls `approve_plan(self.steps(), calls, mode)`; `user_confirm` returns `confirmed = human::confirm(title or "handsfree", message, timeout)`; `user_notify` returns `acknowledged = human::notify(...)`.
- handsfree: in `gui.rs`, `EguiGui::start` calls `hf_driver::human::install(confirm_box, notify_box)` before `hf_gui::run()`. `confirm_box` is `hf_gui::confirm(title, msg, MessageLevel::Warning, timeout)`; `notify_box` is `hf_gui::ask(title, msg, MessageLevel::Info, MessageButtons::Ok, timeout) == Some(MessageDialogResult::Ok)`. These are two functions in `gui.rs`. A test checks that `install` accepts both (real boxes are never opened in tests).
- Not done: per-step asking (`before_call` returns nothing and the step policy is not built).

## Project Structure

```
crates/hf-driver/src/human.rs, human_tests.rs   # new
crates/hf-driver/src/error.rs                   # + Denied
crates/hf-driver/src/lib.rs                     # pub mod human
crates/hf-driver/tests/human_denied.rs          # nothing installed
crates/hf-driver/tests/human_installed.rs       # fakes installed
crates/hf-driver-a11y/src/driver.rs, steps.rs   # begin_plan, two steps
crates/hf-driver-a11y/tests/common_steps.rs     # unsupported test replaced
crates/hf-driver-a11y/tests/plan_approval.rs    # begin_plan through run_sequence
crates/handsfree/src/gui.rs, Cargo.toml         # install the dialogs
help/README.md, docs/drivers/README.md, docs/drivers/a11y/README.md
```

**Structure Decision**: existing workspace layout; one new module in hf-driver.

## Complexity Tracking

No charter violations. Open choice for the owner: per-step asking and a plan-question timeout (see decisions in the ledger).

## Implementation Concern Map

### IC-01 — Hook and plan approval in hf-driver
Covers FR-001, FR-002, FR-003, FR-004, NFR-001, NFR-003, C-002. Tests first.

### IC-02 — Accessibility driver and the app
Covers FR-005, FR-006, FR-007, FR-008. Depends on IC-01.

### IC-03 — Docs and help
Covers FR-009. Depends on IC-01 and IC-02 (final behaviour).
