# Plan

Status: draft

`SequencePlan` (in `hf-driver`, `plan.rs`) is both the JSON document of a plan and the plan that runs: `Plan` is a trait, `SequencePlan` a plain struct that derives serde and a JSON Schema (`schemars::schema_for!(SequencePlan)`). There is no separate definition type and no conversion. The body types (nodes, step spec, step ids) are in `plan_tree.rs`.

The paragraphs on what a plan is, how it connects to the step tools, running a step, the step spec, step ids and the example are files in `crates/hf-driver/docs/plan/` (included into the rustdoc, so also into the JSON schema of the `plan` and `plan_and_run` tools); the example is `example_seq.json`, parsed by a test. This page has the rest.

The `plan` (on `PlannerServer`), `run` and `plan_and_run` (on `RunnerServer`) MCP tools load a plan document into the driver (`add_plan`, every revision kept) and record a run of it (`add_run`) and run it (`do_run`, see [Running a step](#running-a-step) and [architecture](architecture.md#planner-and-runner-servers)). A step's `method` and `args` are reference only: the client calls the step's tool.

## `SequencePlan`

`{id, rev, name, descr, kind, warn_on_fail, pre_delay_ms, post_delay_ms, steps}`. `rev` is a number that grows each time the document changes; `steps` is the tree, a list of nodes. Unknown members are errors.

- `kind` is a string, `"sequence"` when left out (`Plan::kind()`). It is not an enum and nothing checks it against a registry.
- `warn_on_fail` (optional) is a list of step ids whose failure only warns, besides steps that set `warn_on_fail` themselves.
- `pre_delay_ms` and `post_delay_ms` (optional, 3000 each) are the wait before a step is released and after its result came, unless a step or the settings say otherwise (see [Running a step](#running-a-step)).

Running: `next_steps` walks the tree and gives the first plain step, in tree order, that the run has neither completed nor skipped. A step's `pre_conds` (failure skips the step), `post_conds` (failure ends the run unless `warn_on_fail`) come from its spec. The run ends with `run_end`.

**`loop` is not built yet.** A run that reaches a `loop` node fails (`Run::fail`) with a message naming the node (`loop node 2 is not supported yet`). The planned semantics: a loop repeats its body while the `cond` holds, up to `max_passes`, with pass suffix ids such as `3#2.1`. Plain steps, sequences and `branch` nodes work ([Branch](#branch)).

## Running a step

`Driver::do_run` calls `init_run`, then `do_run_step(run, plan, step_id)` for each step the plan gives, and at the end `deinit_run` (the `A11yDriver` drops the run's engine; `run_step` drops the step's `step_start` key, and the middleware forgets a failed request in `on_error`). The step's settings come from `Plan::step_spec(step_id)`, the raw `StepSpec`; `do_run_step` merges them with the plan's and the driver's. `do_run_step`:

1. Starts the pre-delay and, while it runs, gives the run's engine the results so far (`Driver::set_vars(run_id, run.results())`: one shared map from step id to result, never copied; a condition reads `steps[step_id]`, and an unknown id is an evaluation error) and evaluates the `pre_conds` with `Driver::eval_expr(run_id, expr)`, which `A11yDriver` forwards to the run's `CelSeqEngine::eval` (the `cel` crate, ADR 0002; a JSON value, and `do_run_step` needs a bool). `set_vars` is the engine's only blocking call. The values go to the run (`Run::set_pre_conds`). A false one skips the step (`Run::skip`) without any wait. Else it waits for the pre-delay to end.
2. `Driver::run_step` releases the step and waits for its tool's result. The engine does not call the tool; the client does, with a `run_cxt`. In `A11yDriver`, `run_step` adds the key `(plan_id, run_id, step_id)` to the `step_start` map, which `step_turn` (run by the `CoordMiddleware` before the tool) waits for. When the tool returns, the middleware's `on_response` calls `Driver::complete_step(run_cxt, result)`. The `A11yDriver` records the result on the run (`Run::complete`, so the step stream moves on) and adds `{step_result, timestamp}` to the `tool_results` map, which `run_step` waits on. A tool that fails fails the run. There is no timeout yet.
3. Starts the post-delay and, while it runs, evaluates the `post_conds` the same way (`set_vars` again, so the step's own result is in the map; the values go to `Run::set_post_conds`). A false one fails the run, or only warns (`Run::warn`) when the step is `warn_on_fail`. Then it waits for the post-delay to end.

`A11yDriver` keeps the maps `step_start` and `tool_results`, keyed by `(plan_id, run_id, step_id)`. The values of the conditions are on the `Run` (`Run::pre_conds`, `Run::post_conds`).

The waits are in milliseconds, the first that is set winning: the settings (`run.pre_step_delay_ms`, `run.post_step_delay_ms`), the step's own, the plan's (3000 by default). `approval` and `danger` are not applied yet (epic hf-k3q.9).

## Conditions

A condition is an `Expr` of scheme `cel`, kind `bool`. `CelSeqEngine` evaluates it with the `cel` crate (standard library and macros: `has`, `exists`, `size`, `in`...). The one variable is `steps`, a map from step id to that step's tool result, so `steps['1'].ok` or `size(steps['3.1']) > 0`. JSON integers are CEL `int`s (a `uint` only past `i64::MAX`), so they add and compare with plain literals. A step that is not done is not in `steps`: reading it is an evaluation error and fails the run; `'2' in steps` asks without one. An expression is parsed once per run. Not done yet: limits on size and time (parked, security epic), the ADR's other variables (`params`, `obs`, `run`, `state`, `now`) and host functions. ADR 0002 says a guard error counts as false; here an error fails the run.

## Nodes

A node is a JSON object tagged by `kind`:

| kind | members besides `title` and `descr` |
|---|---|
| `step` | the [step spec](#step-spec) members |
| `sequence` | `steps`: nodes, one after the other |
| `loop` | `body`: nodes of one pass; `cond` (a CEL bool `Expr`, go on while true); `max_passes` |
| `branch` | `cond` (CEL: a bool, or a number that picks the branch); `then`: nodes (branch 1); `else`: nodes (branch 2) |

## Step spec

`title`, `descr`, `notes`, `pre_conds` and `post_conds` (lists of `Expr`s of kind `bool`, scheme `cel`), `method` (the tool name) and `args` (a JSON object), `approval`, `danger`, `warn_on_fail`, `timeout_ms`, `pre_delay_ms`, `post_delay_ms`, `args_overrides` (argument name to `Expr`), `next` and `on_fail` (step ids; not checked against the tree). Every member may be left out; `approval` then is `inherit`, `danger` is `safe` and `warn_on_fail` is `false`. Steps have no names of their own: the id is the only handle.

- `approval`: `inherit` or `ask`. A plan may only tighten it.
- `danger`: `safe`, `caution`, `dangerous`, `critical`, lowest first. A plan may only raise it.

## Step ids

`StepId` is an outline id the system assigns by position: `3.2.1` is the first child of the second child of the third node. Numbers start at 1 without leading zeros; the depth is the number of segments; the plan id is not part of it. A loop pass is a suffix on the block's segment: `3#2.1` is the first child of the second pass of block 3.

`assign_ids(plan.steps())` (also `SequencePlan::step_ids()`) returns `(StepId, &Node)` pairs in document order, a block before its children. The children of a branch carry the branch: `4-1.1` is the first step of branch 1 (`then`) of node 4 and `4-2.1` the first of branch 2 (`else`); numbers start at 1 and branch 0 is reserved. It is a static fact, so `assign_ids` gives it, unlike a pass. Pass suffixes are never assigned by it, they belong to a run (`StepId::with_pass`).

A `StepId` is a string in JSON; its schema is a string with the pattern `^[1-9][0-9]*(#[1-9][0-9]*)?(-[1-9][0-9]*)?(\.[1-9][0-9]*(#[1-9][0-9]*)?(-[1-9][0-9]*)?)*$` (`STEP_ID_PATTERN`). Helpers: `child(n)`, `with_pass(n)`, `with_branch(n)`, `depth()`, `parent()`, `segments()`. An empty text, an empty segment, a zero, a leading zero, a bad pass or branch or a character other than digits, `.`, `#` and `-` is a `StepIdError`.

## Example

```json
{
  "id": "demo", "rev": 1, "name": "Demo", "kind": "sequence",
  "steps": [
    { "kind": "step", "title": "open", "method": "launch_program", "args": { "program": "gedit" }, "approval": "ask" },
    { "kind": "branch", "cond": { "scheme": "cel", "kind": "bool", "body": "ready" },
      "then": [ { "kind": "step", "title": "go" } ],
      "else": [ { "kind": "step", "title": "wait" } ] }
  ]
}
```

The ids are `1`, `2`, `2-1.1` and `2-2.1`.

## Decisions

1. Revisions. The driver keeps every revision of its plans, keyed by plan id and rev. A revision never changes: adding an id and rev that already exist is an error, and a changed plan is a new rev. A lookup by id gives the latest rev; a lookup by id and rev gives exactly that one. A run names the exact rev it follows (`plan_id`, `plan_rev`) and keeps it when newer revs are added.
2. Approval. A plan can ask for approval itself: `user_confirm` and the like are ordinary steps. A run also has an approval policy, the settings mode (`none`, `at_start`, `per_step_act`, `per_step`). Both exist. The engine applies the policy on the plan and run path, reusing `approve_plan`. This is design only; it is not built yet.

## Branch

A node `{"kind": "branch", "cond": Expr, "then": nodes, "else": nodes}`. The `cond` is a CEL expression that gives a bool or a number: the number is the branch, from 1 (0 is reserved), and a bool is `cond ? 1 : 2` (`then` is branch 1, `else` branch 2). A number with no such branch skips the node (`Run::skip`); a value that is not a whole number or a bool fails the run.

How it runs: `next_steps` gives an undecided branch node as its own id. `do_run` sees `Plan::branch(id)` is set and calls `do_run_branch`: `set_vars` with the results so far, `eval_expr` on the `cond`, then `Run::choose(id, branch)`. From then on the walk goes through the chosen branch only (`Run::is_finished` counts a decided node as done, so the step stream moves on). A branch node has no delays and no result of its own.

Ids carry the branch: `4-1.1` is the first step of branch 1 of node 4 and `4-2.1` the first of branch 2. `Segment` has `branch`, `StepId::with_branch(n)` builds it, and the pattern is `3`, `3.2.1`, `3#2.1`, `4-1.2`.
3. The model sends the whole plan at once. `plan_and_run` and every step's tool call go out together; each step call waits for its release and the order is the server's ([ADR 0009](../adr/0009-the-model-sends-the-whole-plan-at-once.md)). Changing the design to suit a client that runs a turn's calls one after another (a `run` that returns at once, calling the steps in order, a status tool to poll) is wrong and rejected.
