# Mission Specification: Async steps and dialogs

**Mission Branch**: `feat/async-steps-dialogs`  
**Created**: 2026-12-06  
**Status**: Draft  
**Input**: User description: "All driver steps become async fn; blocking xa11y and process bodies run in spawn_blocking; hf_gui gets async ask and confirm (dialog on its own thread, answer over a oneshot, awaited with tokio::time::timeout); user_confirm and user_notify use them through async hooks in hf_driver::human; the plan approval question gets a timeout and counts a timeout as No. Bead hf-coy.6."

## Domain Language

- **Step**: one method of `A11yDriver` tagged `#[step_read]` or `#[step_act]` inside the `#[driver]` block; pmcp's `#[mcp_server]` turns it into an MCP tool.
- **Blocking body**: the part of a step that calls xa11y (which talks to the desktop), starts a process or touches the clipboard. It can take long and cannot be awaited.
- **Dialog thread**: the one thread a native message box runs on, so it never occupies a runtime worker.
- **Hook**: the pair of functions the host installs in `hf_driver::human` so the driver can ask the human without knowing about `hf-gui` or `rfd`.
- **Approval timeout**: `run.approval_timeout_secs` (hf-config), handed to the driver as `A11yDriver::approval_timeout()`.
- **Timed out**: nobody answered in time. A timed-out native box stays on screen (it cannot be closed from outside) but its late answer is ignored; the step stops waiting and counts it as No.
- **Avoid**: "async dialog type"; there are only functions.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A waiting step does not stall the server (Priority: P1)

An agent calls `a11y_user_confirm`. The question is on screen until the human answers. Meanwhile another run on the same server calls `a11y_window_info` and gets its answer at once.

**Why this priority**: it is the reason for the whole mission.

**Independent Test**: with fake hooks that answer late, a second step call completes on a single runtime thread while the first is still waiting.

**Acceptance Scenarios**:

1. **Given** a `user_confirm` call waiting for the human, **When** another step is called, **Then** it completes before the first is answered.
2. **Given** the human presses Yes, **Then** `confirmed` is `true`; No, a closed box, a timeout and no dialog installed are `false`.

---

### User Story 2 - Blocking work leaves the runtime alone (Priority: P1)

Every step is an `async fn`. Resolving a target, capturing a tree, performing an action, launching a program and the clipboard work run on the blocking pool, so a slow desktop call does not hold a runtime worker.

**Acceptance Scenarios**:

1. **Given** a step with a blocking body that takes a while, **When** another future is polled on the same single-thread runtime, **Then** it makes progress.
2. **Given** the blocking body panics, **Then** the step returns a `StepError`, never a panic into the server.

---

### User Story 3 - The plan question gives up (Priority: P1)

Before a plan that acts, the human is asked one Yes/No question. If nobody answers within the approval timeout, the plan is denied as if the human said No, and the sequence stops.

**Acceptance Scenarios**:

1. **Given** a hook that never answers and a timeout of 50 ms, **When** the plan is approved, **Then** it returns `StepError::Denied` after about 50 ms.
2. **Given** a Yes within the timeout, **Then** the plan runs.
3. **Given** `A11yDriver::with_approval(mode, timeout)`, **Then** `begin_plan` uses that timeout.

---

### User Story 4 - Other code awaits dialogs too (Priority: P2)

`hf_gui::ask_async` and `hf_gui::confirm_async` are the awaitable twins of `ask` and `confirm`, for any async caller.

**Acceptance Scenarios**:

1. **Given** a box and a timeout, **When** nobody answers, **Then** `ask_async` returns `None` and `confirm_async` returns `false`.
2. **Given** no timeout, **Then** the future waits as long as the box is open.

### Edge Cases

- A timed-out box stays on screen and its late answer is dropped without panic.
- The dialog thread panics: the future ends with `None` / `false`.
- The hook is not installed: `confirm` and `notify` answer `false`, `approve_plan` denies, at once.
- A step future dropped (the client cancelled) while its box is open: the box stays; nothing waits for it.
- `tokio::time::timeout` needs a tokio runtime; the async dialog functions are documented to be called from one.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every step of `A11yDriver` is an `async fn`: `call_llm`, `call_jev`, `window_info`, `node_info`, `tree`, `user_confirm`, `user_notify`, `run_end`, `focus`, `close_window`, `invoke`, `click`, `set_value`, `type_text`, `launch_program`, `open_target`, `clipboard_copy`, `clipboard_paste`.
- **FR-002**: The blocking bodies (target resolution and xa11y calls, `launch_program`, `open_target`, the clipboard steps) run inside `tokio::task::spawn_blocking`; a join error becomes a `StepError`. `run_end`, `call_llm` and `call_jev` do no blocking work and run as they are.
- **FR-003**: A spike shows that `#[driver]`, `#[step_read]`/`#[step_act]` and pmcp's `#[mcp_server]` accept async methods; the result is in `research.md` of this mission. A test builds a pmcp server from the driver and calls a step through it.
- **FR-004**: `hf_gui::ask_async(title, message, level, buttons, timeout)` returns `Option<MessageDialogResult>` and `hf_gui::confirm_async(title, message, level, timeout)` returns `bool`. The box runs on its own thread, the answer comes over a `tokio::sync::oneshot`, and a timeout is applied with `tokio::time::timeout`. The existing blocking `ask` and `confirm` stay.
- **FR-005**: `hf_driver::human` hooks are async: `DialogFn` takes owned strings and returns a boxed `Send` future of `bool`; `confirm` and `notify` are `async fn`. `hf-driver` depends on neither `hf-gui` nor `rfd`.
- **FR-006**: The `handsfree` crate installs hooks that call `hf_gui::confirm_async` and `hf_gui::ask_async` (OK button).
- **FR-007**: `user_confirm` and `user_notify` await the hooks and keep their documented answers (`false` unless Yes/OK).
- **FR-008**: `human::approve_plan` takes the approval timeout, passes it to the hook and also bounds the wait with `tokio::time::timeout`; a timeout is `StepError::Denied`. It is `async`, so `Driver::begin_plan` and `run_sequence` become async; sequence steps stay plain functions.
- **FR-009**: `A11yDriver::begin_plan` passes `approval_timeout()`.
- **FR-010**: `hf_driver::utils::sync_block_on` is removed because nothing but its own tests uses it.
- **FR-011**: Every direct caller and every test awaits (`#[tokio::test]`).
- **FR-012**: No new dependency. `tokio` (a workspace dependency, features `sync` and `time` only) is added to `hf-gui`; `rt` is declared for `hf-driver-a11y`.
- **FR-013**: Every new public item is documented; `docs/drivers/step-macros.md`, `docs/drivers/architecture.md`, `docs/drivers/README.md`, `docs/drivers/a11y/README.md` and `docs/tech-stack/gui.md` describe the async steps, hooks and timeout.

### Non-Functional Requirements

- **NFR-001**: `cargo fmt`, `cargo clippy -p hf-driver -p hf-driver-a11y -p hf-driver-macros -p hf-gui -p handsfree -p hf-handeye-core --all-targets -- -D warnings` and `cargo test` for those crates pass, without a display.
- **NFR-002**: Each requirement has a test; a real dialog is never opened by a test.
- **NFR-003**: Out of scope: moving approval to the middleware or the Plan path, and registering steps in the old `StepSet`. No `OrExpr`.

## Success Criteria

- All 18 steps are `async fn` and the pmcp tool list is unchanged.
- A step waiting on the human does not delay another run's step (test).
- A plan question nobody answers is denied after the approval timeout (test).

## Assumptions

- The real native boxes and a real desktop are checked by the owner; this branch could not show them.
- `spawn_blocking` is acceptable for xa11y calls: they are `Send` closures over owned inputs and provider handles.
- Decisions taken without asking are in the decision ledger of this mission.
