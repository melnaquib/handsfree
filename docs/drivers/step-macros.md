# Step macros

Status: partly built. What exists is marked **built**; the rest is design.

A step is one thing a driver can do: click, set a value, read a node. It is a plain function that takes only the parameters it needs and can be called directly. Two attribute macros, `#[step_read]` and `#[step_act]` (crate `hf-driver-macros`, re-exported by `hf-driver`), tag it.

```rust
#[step_act]
/// Presses a button.
pub fn click(node: Target) -> StepResult { … }
```

## The tags (built)

- `#[step_read]` marks a step that only looks, `#[step_act]` one that can change something. The tag, not an argument, decides `read_only`; writing `read_only` is a compile error.
- Both parse their arguments with darling and check them (an unknown group, member or value is a compile error), set `safety.read_only` from the tag, and then chain three macros in this order, each in its own file (`crates/hf-driver-macros/src/`) and each given the arguments and the item: `step_params_expr` (a parameter given as an expression), `step_run_cxt` (the run context) and `step_doc` (the doc paragraph). They are empty for now and leave the function as written. Nothing reads the arguments yet, and the tags do not register the step: registration (`StepSet::add_read` and `add_act` by hand today) is for the tags later.
- The arguments are `StepProcArgs` in `crates/hf-driver-macros/src/step_args.rs`: four groups, each optional, each member optional. A member left out takes the default of the step's kind.

| Group | Members | Used for |
|---|---|---|
| `safety` | `read_only`, `destructive`, `idempotent`, `open_world` | the MCP tool annotations |
| `limits` | `timeout_ms`, `cancellable`, `max_result_bytes` | bounds on a call |
| `security` | `permission`, `sensitive_output` | what a step needs and what it returns |
| `plan` | `settle_delay_ms`, `screenshot` (`none`, `after`, `before_after`), `changes_ui`, `save_point` (`none`, `marks`, `requires`), `uses_input`, `needs_focus`, `human_ix` (`none`, `notify`, `wait`) | hints for running the step inside a plan |

Parked, not in the code: `platforms`, `limits.cost`.

```rust
#[step_act(safety(destructive = false), plan(settle_delay_ms = 300, screenshot = "after"))]
```

A tag lists only what differs from the default. `#[step_act]` alone is the default act step.

## Defaults (design)

The resolved metadata of a step (`StepMeta`: no `Option`, every member has a value) is not written yet. Its defaults:

| Member | `step_read` | `step_act` |
|---|---|---|
| `read_only` | true | false |
| `destructive` | false | true |
| `idempotent` | true | false |
| `changes_ui` | false | true |

Every other member is the same for both kinds: `open_world` true, `uses_input` true, `needs_focus` true, `cancellable` false, `sensitive_output` false, `save_point` none, `screenshot` none, `human_ix` none, `settle_delay_ms` 0, and `timeout_ms`, `max_result_bytes` and `permission` unset (the engine's value).

Everything in these groups is a hint. Whether a step may run is not decided here.

## Target and Expr (built)

- `Expr` (`hf-core`) is a reference to something a plan names: `{scheme, kind, body}`, all three given. The scheme says who resolves the body (`xa11y_stable_id`, `xa11y_selector`, `cel`) and the kind what it resolves to (`element`, `window`, `string`). `OrExpr<T>` (`hf-core`) is a parameter given either as its value or as an `Expr`.
- A step takes the target it works on as a parameter. The accessibility driver uses `Target`: an xa11y `Element`, or an `Expr` that names one. An `Expr` is not resolved yet, so a step given one fails with `unsupported`.
- The scheme planned for ids is `xa11y_stable_id`: an element's `stable_id` (see xa11y), selected with `[stable_id="…"]`.

## Not decided

- Registration by the tags (and the shape the registry calls: `fn(target, args, ctx)` today).
- Letting any argument be given as an `Expr` computed when the step runs (CEL), which would replace the `$call[N]` references of `run_sequence`.
- The plan wrapper: policy, approval, audit and ids belong there, not in a step. It is designed separately.
- A run context for a step (`driver_id`, `plan_id`, `run_id`, `step_idx`), injected and kept out of the tool schema.
