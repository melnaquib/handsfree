# Drivers

Status: draft

A driver is the part of the system that touches one platform or application. There is one driver per platform: the accessibility driver covers both reading and acting. Epics only split the work; they do not split drivers.

Guides: [accessibility driver](a11y/README.md), [step macros](step-macros.md), [architecture](architecture.md), [plan](plan.md) (`SequencePlan`: the JSON document and the runnable plan).

## The `hf-driver` crate

Shared machinery that every driver crate uses. It holds no plan logic: a plan is delivered to the driver as is and the driver executes it, whether it is a single step, a sequence, an FSM or a decision tree.

- **A step is a plain function** that takes only the parameters it needs and can be called directly, for example `fn invoke(node: Target, name: String) -> StepResult` in the accessibility driver. `#[step_read]` and `#[step_act]` (from `hf-driver-macros`, re-exported by `hf-driver`) tag it and take the optional groups `safety`, `limits`, `security` and `plan`, which are checked and not used yet. Registering steps with `step_read!` and `step_act!` and calling them by name comes later.
- **The registry's shape is a plain function.** `fn(target: Option<&str>, args: serde_json::Value) -> Result<serde_json::Value, StepError>`, or the same with the run context as an optional third parameter, `ctx: Option<&DriverRunContext<R>>`; `IntoStep` accepts either. A step that needs the context and gets `None` returns `StepError::NoContext`. Helpers: `require_target::<T>()` parses the target once into a typed id (or `MissingTarget` / `BadTarget`), `parse_args::<A>()` deserializes the arguments (`null` counts as `{}`), `reply()` serializes the result.
- **`Expr`** is a reference to something a plan names: `{scheme?, type?, body}`. A member left out takes its default; the scheme says who resolves the body (`xa11y_stable_id`, `xa11y_selector`, `cel`).
- **Steps are registered by name** into two maps on a `StepSet`: `add_read(name, f)` and `add_act(name, f)`. A name can be registered once across both maps; a clash is a `BuildError`. Read and act do the same thing mechanically; the maps record which steps can change anything. The `#[step_read]` and `#[step_act]` tags will do the registering later; a later layer (for example the handeye crate) turns the registered steps into MCP tools and can mark read steps as read only.
- **`run_sequence`** runs a list of calls `{step, target?, args?}` in order through the same registry and stops at the first failure, returning the results so far. A string that is exactly `$call[N]` plus a path (`$call[0].nodes[1].id`) in a target or in the arguments is replaced by that field of the result of the earlier step `N`; unknown steps, bad reference syntax and references to later steps are found before anything runs; a path that is missing from a result is found when its step runs, after the earlier steps have acted. A literal text that starts with `$call[` cannot be passed. Every step still enforces its own policy.
- **Asking the human** is `hf_driver::human`: the host installs two plain functions once (`human::install(confirm, notify)`; each takes the title, message and timeout as owned values and returns a boxed future of `bool`, `DialogFuture`; the app installs the `hf-gui` message boxes (`confirm_async`, `ask_async`) when the tray starts, so this crate never depends on the GUI). `human::confirm` and `human::notify` are `async` and answer `false` when nothing is installed, and `human::approve_plan(steps, calls, mode, timeout)` is `async` and asks one Yes/No question (step names only, no arguments) before a plan that has an act step, unless the mode is `none`; the human has `timeout` (the driver's approval timeout) to answer; No, a closed box, no answer in time (the box stays on screen) or nothing installed is `StepError::Denied`. `Driver::begin_plan` and `run_sequence` are async for that wait. `per_step_act` and `per_step` ask the same one question until the step policy exists.
- **Approval of a sequence** (a param of `begin_plan`) is `none`, `at_start` (default), `per_step_act` or `per_step`. The driver is configured with one (`Driver::sequence_approval`); a call may only ask for a stricter one. Drivers get `begin_plan`, `before_call` and `end_plan` hooks. The host sets the configured mode and the approval timeout in the settings file, group `[run]`: `sequence_approval` (`none`, `at_start`, `per_step_act`, `per_step`; default `at_start`) and `approval_timeout_secs` (seconds, greater than 0, default 120); the settings dialog edits both. `hf_config::SequenceApproval` converts into `ApprovalMode`, and `A11yDriver::with_approval(mode, timeout)` gives the accessibility driver its `sequence_approval()` and `approval_timeout()`; `handsfree`'s `RunConfig::a11y_driver()` builds it from the settings. The timeout is stored and readable; nothing uses it yet.
- **`driver_caps`** reports what the driver supports: its description, the registered read and act step names, and an explicit `Discovery` declaration (`list_windows`, `search`).
- **Discovery is not a step.** `Driver::list_windows` and `Driver::search` find things and issue ids. Their default says "unsupported"; a driver overrides what it has and declares it in the caps.
- **`start_run()`** gives a `DriverRunContext<R>` with a `ToolSession` (empty for now) and the driver's own run state `R` (the accessibility driver has none for now). A driver without state returns `DriverRunContext::empty()`.

```rust
fn steps() -> Result<StepSet<MyDriver>, BuildError> {
    let mut set = StepSet::new("my driver").with_discovery(Discovery { list_windows: true, search: false });
    set.add_read("node_info", node_info)?;
    set.add_act("launch", launch_program)?;
    Ok(set)
}
```
