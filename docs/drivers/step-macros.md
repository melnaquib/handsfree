# Step macros

Status: partly built. What exists is marked **built**; the rest is design.

A step is one thing a driver can do: click, set a value, read a node. It is a method of the driver that takes one `<Step>StepInput` struct and returns a `<Step>StepOutput`, and can be called directly. Two attribute macros, `#[step_read]` and `#[step_act]` (crate `hf-driver-macros`, re-exported by `hf-driver`), tag it. `#[driver]` on the `impl` block turns the tagged methods into MCP tools.

```rust
/// Input of `click`.
#[step_act_input]
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ClickStepInput {
    /// The node to click.
    pub node: Target,
    // `run_cxt: Option<RunContext>` is added last by `step_act_input`.
}

#[step_act_output]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ClickStepOutput {
    pub dispatched: bool,
}

#[driver(prefix = "a11y")]
impl A11yDriver {
    /// Presses a button.
    #[step_act]
    pub async fn click(
        &self,
        input: ClickStepInput,
        _extra: RequestHandlerExtra,
    ) -> Result<ClickStepOutput, StepError> { … }
}
```

Every step is an `async fn` (see "Async steps" below). Every step also takes `_extra: pmcp::RequestHandlerExtra` as its last parameter (cancellation, progress and auth context from the server; pmcp's `#[mcp_tool]` recognises it by its type and a direct call passes `RequestHandlerExtra::default()`).

One input struct and one output struct per step, because pmcp's `#[mcp_tool]` takes at most one argument parameter. The four tags `step_read_input`, `step_read_output`, `step_act_input` and `step_act_output` mark those structs. `step_read_input` and `step_act_input` call `step_input`, which appends `run_cxt: Option<::hf_core::RunContext>` as the last field (a compile error if the struct already has one, or is not a struct with named fields), so the author does not write it. The two output tags add nothing. Contract: `kitty-specs/step-args-or-expr-01M91XBS/contracts/step-input-macro.md`.

## The tags (built)

- `#[step_read]` marks a step that only looks, `#[step_act]` one that can change something. The tag, not an argument, decides `read_only`; writing `read_only` is a compile error.
- Both parse their arguments with darling and check them (an unknown group, member or value is a compile error), set `safety.read_only` from the tag, and then run the chain `step_tool`, each link in its own file (`crates/hf-driver-macros/src/`) and given the arguments and the item: `step_coord` (empty for now), `step_doc` (a doc paragraph that tells the caller that every argument can be replaced through `run_cxt.args_overrides`, what `scheme` and `kind` mean, and that overrides are ignored for now, before the step's own doc, and after it a `# Notes` section: always there, then one line for each of `limits`, `security` and `plan` with a member set, like `limits: {timeout_ms: 5000, cancellable: true}`) and last `mcp_tool` (pmcp's `#[mcp_tool]`, with the `safety` members that are set as its `annotations`). The input struct takes each parameter as a field, and `run_cxt` is added to it by `step_input`. Nothing else reads the arguments yet, and the tags do not register the step.
- Tool description: pmcp takes it from the method's rustdoc: the `step_doc` paragraph, the step's own doc, then the notes.
- `#[driver]` runs the chain itself on each tagged method, because pmcp's `#[mcp_server]` on the block expands first and would never see the tags. It then puts `#[::pmcp::mcp_server]` on the block. `#[driver(prefix = "a11y")]` names the tools `a11y_<method>` and defines a `driver_prefix!()` macro that expands into the prefix. A type can have only one `#[driver]` block, because `#[mcp_server]` implements `pmcp::McpServer` for it.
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

## Target, Expr and argument overrides

Built (`hf-core`):

- `Expr` is a reference to something a plan names: `{scheme, kind, body}`, all three given, no other member.
  - `scheme` says who reads `body`. Only the schemes that exist today are listed: `xa11y_stable_id` and `xa11y_selector` look an element up (the first by an element's `stable_id`, see xa11y, the second by a selector); `cel` computes a value.
  - `kind` is a free `String` saying what comes out. Documented values: `element`, `window`, `string`, `bool`, `json`. Nothing checks the value.
- `RunContext` is `{driver_id, plan_id, run_id, step_id, args_overrides}`. `args_overrides` is optional: a map of argument name to `Expr`. It says that the plan replaces that argument with the result of the `Expr`. Contract: `kitty-specs/step-args-or-expr-01M91XBS/contracts/run-context.schema.md`.

Design (WP03 and WP04 of the mission `step-args-or-expr`, landing in other lanes):

- `Target` is an xa11y selector string, not an `Element` or an `Expr`. A step that works on a node takes it as that string.
- The hand-written inputs lose their own `run_cxt` field; `step_input` adds it.
- Step inputs are plain JSON types: no `Expr`, `OrExpr` or marker inside them. An argument is replaced only through `run_cxt.args_overrides`, not by giving an `Expr` in its place in the step call.

Not built: nothing reads `args_overrides`. A step ignores it, and a call that carries overrides runs with the arguments it was given. The middleware that checks the keys and evaluates the `Expr`s is bead hf-coy.5; until it exists the docs of every step say that overrides are ignored.

## Async steps (built)

- Every step of `A11yDriver` is an `async fn`. pmcp's `#[mcp_server]` supports async methods: it records `asyncness` per method and generates `.await` on the call (`pmcp-macros` 0.6.2, `mcp_server.rs`); `#[driver]` and the `step_*` tags never look at the signature, so `async` passes through. Spiked first (compile of one async step, then the whole set, plus a `tools/call` test through a pmcp server): `kitty-specs/async-steps-dialogs-01M96DJB/research.md`.
- The generated handler is `#[async_trait]`, so a step future must be `Send`. A step that calls xa11y, starts a process or uses the clipboard runs its body in one `spawn_blocking` closure (`blocking` in `crates/hf-driver-a11y/src/driver.rs`): the step clones the driver (a cheap `Arc` clone), moves its input in, and resolves the target inside the closure, so no xa11y element is held across an `.await`. A panic in the closure becomes `StepError::Failed`. `run_end`, `call_llm` and `call_jev` do no blocking work.
- A step that asks the human (`user_confirm`, `user_notify`) awaits the hook of `hf_driver::human`; only that step waits, and another step of the same server runs meanwhile (tested on a one-thread runtime).
- A direct call and a test awaits the step: `d.click(input, RequestHandlerExtra::default()).await`, under `#[tokio::test]`.

## Not decided

- Registration by the tags (and the shape the registry calls: `fn(target, args, ctx)` today).
- Evaluating `args_overrides` (CEL, which would replace the `$call[N]` references of `run_sequence`): the middleware of bead hf-coy.5.
- The plan wrapper: policy, approval, audit and ids belong there, not in a step. It is designed separately.
- What the run context (`run_cxt`: `driver_id`, `plan_id`, `run_id`, `step_id`) is used for. It is the optional last field of every step input, added by `step_input`, so it is in the input schema and pmcp deserializes it. `CoordMiddleware` finds the driver by its `driver_id` and gives it, as the JSON it came in, to the driver's `step_turn` before the tool runs, and then runs its own `eval_overrides` on the arguments (empty for now).
