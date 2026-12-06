# Implementation Plan: Async steps and dialogs

**Branch**: `feat/async-steps-dialogs` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/async-steps-dialogs-01M96DJB/spec.md`

Branch contract: current branch `feat/async-steps-dialogs`; planning base `feat/async-steps-dialogs`; final merge target `feat/async-steps-dialogs` (the owner merges into `main` locally).

## Summary

Make every `A11yDriver` step an `async fn` (spike in [research.md](research.md): the macro chain accepts it). Blocking bodies run in one `spawn_blocking` closure each. `hf-gui` gets `ask_async` and `confirm_async`. The `hf_driver::human` hooks become async, `approve_plan` takes a timeout, and `Driver::begin_plan` and `run_sequence` become async to await it. `sync_block_on` goes.

## Technical Context

**Language/Version**: Rust (workspace toolchain)
**Primary Dependencies**: `tokio` (workspace) gets a `hf-gui` edge with `sync`, `time`; `hf-driver-a11y` declares `rt`; `pmcp` 2.23 / `pmcp-macros` 0.6.2 unchanged
**Testing**: `#[tokio::test]` (current thread) for the steps, the hooks and the no-stall check; unit tests in `hf-gui` for the async dialog helper with a fake blocking closure (no real box)
**Constraints**: step futures must be `Send` (handler is `#[async_trait]`); no xa11y `Element` across an `.await`; `hf-driver` stays free of `hf-gui` and `rfd`

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none new to the workspace; one tokio edge for hf-gui, flagged |
| Plain functions, no new types in hf-gui | two functions; no type |
| Tests first | each WP starts with failing tests |
| Docs with change | docs/drivers and docs/tech-stack updated in WP05 |
| Out of scope | approval to middleware/Plan; StepSet registration; OrExpr |

## Design

### hf-gui (`dialog.rs`, additions only)

- `async fn ask_async(title, message, level, buttons, timeout) -> Option<MessageDialogResult>`: build the `rfd::MessageDialog`, spawn a thread that sends `dialog.show()` over a `tokio::sync::oneshot`, await the receiver, bounded by `tokio::time::timeout` when `timeout` is `Some`. A dropped sender (thread panic) and an elapsed timeout are `None`.
- `async fn confirm_async(title, message, level, timeout) -> bool`: `ask_async(.., YesNo, ..) == Some(Yes)`.
- A private generic `wait_async(show, timeout) -> Option<R>` holds the thread, oneshot and timeout so it is unit-tested with a fake closure.
- Re-exported from `lib.rs` on its own `pub use` line.

### hf-driver

- `human.rs`: `pub type DialogFuture = Pin<Box<dyn Future<Output = bool> + Send>>`; `pub type DialogFn = fn(String, String, Option<Duration>) -> DialogFuture`; `confirm` and `notify` are `async fn`; `approve_plan(steps, calls, mode, timeout: Duration)` is `async`, calls the hook with `Some(timeout)` and bounds it with `tokio::time::timeout`; elapsed is `Denied("the plan was not approved")`.
- `lib.rs`: `Driver::begin_plan` returns `impl Future<Output = Result<(), StepError>> + Send`; default is `async { Ok(()) }`.
- `sequence.rs`: `run_sequence` is `async fn`, awaits `begin_plan`; steps unchanged.
- `utils.rs`: `sync_block_on` and its tests removed.

### hf-driver-a11y

- `driver.rs`: `pub(crate) async fn blocking<T>(f: impl FnOnce() -> Result<T, StepError> + Send + 'static) -> Result<T, StepError>` (JoinError becomes `StepError::failed`); `begin_plan` awaits `approve_plan(.., self.approval_timeout())`.
- `steps.rs`: all 18 steps `async fn`. Pattern: `let d = self.clone(); blocking(move || { let el = input.node.resolve(&d.provider()?)?; ... }).await`. `user_confirm`/`user_notify` await `human::confirm`/`notify`. `run_end`, `call_llm`, `call_jev` have no blocking body.
- Tests: every call gets `.await`; new tests for no-stall, panic-to-error, timeout-is-denied.

### handsfree

- `gui.rs`: `confirm_box` and `notify_box` return `DialogFuture` over `hf_gui::confirm_async` / `ask_async`.

### Untested

- Real native boxes and a real desktop (no display here); the xa11y calls on a real tree (the mock provider is used).

## Project Structure

```
crates/hf-gui/Cargo.toml, src/dialog.rs (+ async fns, own test module), src/lib.rs
crates/hf-driver/src/{human,lib,sequence,utils}.rs + tests
crates/hf-driver-a11y/src/{driver,steps}.rs, tests/*.rs, src/clipboard_tests.rs
crates/handsfree/src/gui.rs
docs/drivers/{step-macros,architecture,README,a11y/README}.md, docs/tech-stack/gui.md
```

## Complexity Tracking

None.
