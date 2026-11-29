# Drivers

Status: draft

A driver is the part of the system that touches one platform or application. There is one driver per platform: the accessibility driver covers both reading and acting. Epics only split the work; they do not split drivers.

Guides: [accessibility driver](a11y/README.md).

## The `hf-driver` crate

Shared machinery that every driver crate uses. It holds no plan logic: a plan is delivered to the driver as is and the driver executes it, whether it is a single op, a sequence, an FSM or a decision tree.

- **A step takes only the parameters it needs.** It is a plain function you can call directly, tagged `#[step_read]` or `#[step_act]` (from `hf-driver-macros`, re-exported by `hf-driver`): `fn click(#[target] node: Target) -> OpResult`, `fn invoke(#[target] node: Target, name: String) -> OpResult`. `#[target]` marks the target (parsed from its text, `Option<T>` if it may be missing), `#[ctx]` marks the run context if the step needs one, and every other parameter is an argument read from the JSON object by its name (`Option<_>` if it may be missing). The tags also take the optional groups `safety`, `limits`, `security` and `plan`, which are checked and not used yet.
- **The shape the registry calls** is `fn(target: Option<&str>, args: serde_json::Value) -> Result<serde_json::Value, OpError>`, or the same with the run context as an optional third parameter, `ctx: Option<&DriverRunContext<R>>`. The tag generates it as `name::op` next to the step; `IntoOp` accepts either shape. An op that needs the context and gets `None` returns `OpError::NoContext`. Helpers: `require_target::<T>()` parses the target once into a typed id (or `MissingTarget` / `BadTarget`), `parse_args::<A>()` deserializes the arguments (`null` counts as `{}`), `reply()` serializes the result.
- **`Expr`** is a reference to something a plan names: `{scheme?, type?, body}`. A member left out takes its default; the scheme says who resolves the body (`xa11y_stable_id`, `xa11y_selector`, `cel`).
- **Two macros register tagged steps by name**, into two maps on an `OpSet`: `op_read!(set, a, b, c => "name")` and `op_act!(...)`, which register `a::op` and so on. The name defaults to the function name; `=>` renames. The macros do not touch the function's docs or call any MCP macro: a later layer (for example the handeye crate) turns the registered ops into MCP tools and can mark read ops as read only. A name can be registered once across both maps; a clash is a `BuildError`. Read and act do the same thing mechanically; the maps record which ops can change anything, and a driver runs act ops only through its own enforcement path.
- **`run_sequence`** runs a list of steps `{op, target?, args?}` in order through the same registry and stops at the first failure, returning the results so far. A string that is exactly `$op[N]` plus a path (`$op[0].nodes[1].id`) in a target or in the arguments is replaced by that field of the result of the earlier step `N`; unknown ops, bad reference syntax and references to later steps are found before anything runs; a path that is missing from a result is found when its step runs, after the earlier steps have acted. A literal text that starts with `$op[` cannot be passed. Every op still enforces its own policy.
- **Approval of a sequence** (a param of the plan hooks, which do nothing yet) is `none`, `at_start` (default), `per_step_act` or `per_step`. The driver is configured with one (`Driver::sequence_approval`); a call may only ask for a stricter one. Drivers get `begin_plan` and `end_plan` hooks.
- **`driver_caps`** reports what the driver supports: its description, the registered read and act op names, and an explicit `Discovery` declaration (`list_windows`, `search`).
- **Discovery is not an op.** `Driver::list_windows` and `Driver::search` find things and issue ids. Their default says "unsupported"; a driver overrides what it has and declares it in the caps.
- **`start_run()`** gives a `DriverRunContext<R>` with a `ToolSession` (empty for now) and the driver's own run state `R` (the accessibility driver has none for now). A driver without state returns `DriverRunContext::empty()`.

```rust
fn ops() -> Result<OpSet<MyDriver>, BuildError> {
    let mut set = OpSet::new("my driver").with_discovery(Discovery { list_windows: true, search: false });
    op_read!(set, node_info);
    op_act!(set, press, launch_program => "launch");
    Ok(set)
}
```
