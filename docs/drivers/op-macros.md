# Op macros

Status: design (not built). Today ops are registered with `op_read!` and `op_act!` only; see [drivers](README.md).

An op is a plain function. Two attribute macros on the function add what every op needs, so no op repeats it:

```rust
#[op_arg_expr]
#[driver_op]
/// Presses a button.
fn press(ctx: &RunContext, target: NodeId, args: PressArgs) -> OpResult { … }
```

The macros are applied in this order: `op_arg_expr`, then `driver_op`. `op_read!` and `op_act!` stay as they are: they register the function by name.

Attribute macros are needed because a macro called at the registration site only sees the function's name. These must see its arguments and its docs. Procedural macros live in their own crate, `hf-driver-macros` (new crate: owner approval, [CONTRIBUTING](../../CONTRIBUTING.md) rule 8).

## `op_arg_expr`

An argument can be given as a value or as an expression computed when the step runs.

- The macro generates the call shape: every argument of the function becomes optional (`Option<T>`), and one more field, `_args_override_exprs`, is added. The function itself keeps its plain types.
- `_args_override_exprs` is a JSON object: `"arg_name": {"scheme": "cel", "expr": "…"}`. The name is reserved; no real argument may use it.
- For each argument the generated code takes the expression if there is one, else the value. If there is neither, the call fails with a typed error that names the argument. The check is at run time, so the generated schema shows the arguments as optional.
- `scheme` names the expression language. `cel` is the only one ([ADR 0002](../adr/0002-cel.md)); an unknown scheme is an error found before the plan runs. A plain value needs no expression: it goes in the argument itself. CEL also reads literals (`5`, `'text'`, `[1, 2]`), so a literal can be written as an expression when that is convenient.
- The expression sees the results of earlier steps and the run context. This replaces the `$op[N].path` text in `run_sequence`, together with its limit that a literal starting with `$op[` cannot be passed.
- The result is converted to the type the argument expects. CEL has its own integer, unsigned and double types, so each conversion is tested (for example `1` must not arrive as a double where an integer is expected).
- `hf-driver` does not choose or contain a scheme. An evaluator is handed in through the run context and `hf-driver` holds only the `scheme` string. Nothing in `hf-driver` interprets plans.
- An expression never widens what an op may do: the op enforces its own policy on the resolved value, as before.

## `driver_op`

- Prepends one constant paragraph to the function's doc comment. It tells the model that any argument may be given as an expression and how. The text is kept short because the docs become the tool description.
- Adds the `RunContext` argument: `driver_id`, `plan_id`, `run_id`, `step`. It is filled in by the engine. It is not in the tool schema, so a caller cannot set or forge it, and audit entries take their ids from it. `step` is the step number in a sequence; other plan shapes (FSM, decision tree) use the same field for their own position.
- It is the fixed part of the existing `DriverRunContext<R>`; `R` stays the driver's own state. No second context type is added.

## Open points

- The evaluator's trait and who builds the expression environment.
- Whether a read op and an act op may have different default guards on expressions.
- Names in the generated schema (`schemars`) for the optional arguments.
