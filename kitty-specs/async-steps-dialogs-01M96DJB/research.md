# Research: async steps under `#[driver]`

## Spike: do `#[driver]`, `#[step_read]`/`#[step_act]` and `#[mcp_server]` accept async methods?

**Question.** The owner decided every step becomes `async fn`. Does the macro chain survive it?

**Method.** On a clean checkout of `main` (e0382b7) one step, `window_info`, was changed from `pub fn` to `pub async fn` with no other edit, and `cargo check -p hf-driver-a11y --lib` was run. Then `pmcp-macros` 0.6.2 was read to see what the generated handler does.

**Result: yes.**

1. The crate compiled with the single async step. `#[driver]` (crates/hf-driver-macros/src/driver.rs) only reads the attribute list of each method and passes the method tokens through `step_tool_method`; it never looks at the signature, so `async` is carried along untouched. `mcp_tool_method` puts `#[mcp_tool(...)]` in front of the method, again without touching it.
2. `pmcp-macros` `mcp_server.rs` records `is_async: method.sig.asyncness.is_some()` for tools, prompts and resources (lines 653, 757, 951) and generates `self.server.<method>(args).await?` for an async method and the plain call otherwise (lines 183-184). The generated handler is itself an `#[async_trait]` `handle`, so the future is awaited inside the handler.
3. `#[async_trait]` makes the handler future `Send`, so every step future must be `Send`. This is the one real constraint: no `!Send` value (an xa11y `Element`, a `MutexGuard`) may be held across an `.await`. The plan keeps every blocking body in one `spawn_blocking` closure and awaits only its join handle.
4. Mixed blocks work: `is_async` is per method, so the migration can be done step by step (the mission converts all).

**Consequence.** No change to `hf-driver-macros` is needed. The tests of the mission still call a step through a pmcp server to prove it at run time (FR-003).

## Other findings

- `Driver::step_turn` already returns `impl Future + Send`; the same shape is used for `begin_plan`.
- `sync_block_on` has no user outside `crates/hf-driver/src/utils_tests.rs`; it is removed with its tests.
- `hf_gui::wait` already runs a dialog on a spawned thread when there is a timeout; the async functions use the same thread idea with a oneshot instead of an mpsc channel.
- `rfd::MessageDialog::show` is blocking and `MessageDialog` is `Send` (the existing `wait` moves it into a thread).
