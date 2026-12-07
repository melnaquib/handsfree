# Plan

Status: draft

`SequencePlan` (in `hf-driver`, `plan.rs`) is both the JSON document of a plan and the plan that runs: `Plan` is a trait, `SequencePlan` a plain struct that derives serde and a JSON Schema (`schemars::schema_for!(SequencePlan)`). There is no separate definition type and no conversion. The body types (nodes, step spec, step ids) are in `plan_tree.rs`.

The `plan` (on `PlannerServer`), `run` and `plan_and_run` (on `RunnerServer`) MCP tools load a plan document into the driver (`add_plan`, every revision kept) and record a run of it (`add_run`); `do_run` is empty, so nothing executes yet (see [architecture](architecture.md#planner-and-runner-servers)). A step's `method` and `args` are reference only.

## `SequencePlan`

`{id, rev, name, descr, kind, warn_on_fail, steps}`. `rev` is a number that grows each time the document changes; `steps` is the tree, a list of nodes. Unknown members are errors.

- `kind` is a string, `"sequence"` when left out (`Plan::kind()`). It is not an enum and nothing checks it against a registry.
- `warn_on_fail` (optional) is a list of step ids whose failure only warns, besides steps that set `warn_on_fail` themselves.

Running: `next_steps` walks the tree and gives the first plain step, in tree order, that the run has neither completed nor skipped. A step's `pre_conds` (failure skips the step), `post_conds` (failure ends the run unless `warn_on_fail`) come from its spec. The run ends with `run_end`.

**Unsupported for now: `branch` and `loop`.** Choosing `then`/`else` or repeating a body needs `eval_expr` to evaluate the CEL `cond`, and that is unimplemented. When a run reaches one of these nodes, `next_steps` fails the run (`Run::fail`) with a message naming the node (for example `branch node 2 is not supported yet`) and gives no step. Plain steps and sequences work fully. The planned semantics: a branch takes `then` or `else` by its cond; a loop repeats its body while the cond holds, up to `max_passes`, with pass suffix ids such as `3#2.1`.

## Nodes

A node is a JSON object tagged by `kind`:

| kind | members besides `title` and `descr` |
|---|---|
| `step` | the [step spec](#step-spec) members |
| `sequence` | `steps`: nodes, one after the other |
| `loop` | `body`: nodes of one pass; `cond` (a CEL bool `Expr`, go on while true); `max_passes` |
| `branch` | `cond` (CEL bool `Expr`); `then`: nodes; `else`: nodes |

## Step spec

`title`, `descr`, `notes`, `pre_conds` and `post_conds` (lists of `Expr`s of kind `bool`, scheme `cel`), `method` (the tool name) and `args` (a JSON object), `approval`, `danger`, `warn_on_fail`, `timeout_ms`, `args_overrides` (argument name to `Expr`), `next` and `on_fail` (step ids; not checked against the tree). Every member may be left out; `approval` then is `inherit`, `danger` is `safe` and `warn_on_fail` is `false`. Steps have no names of their own: the id is the only handle.

- `approval`: `inherit` or `ask`. A plan may only tighten it.
- `danger`: `safe`, `caution`, `dangerous`, `critical`, lowest first. A plan may only raise it.

## Step ids

`StepId` is an outline id the system assigns by position: `3.2.1` is the first child of the second child of the third node. Numbers start at 1 without leading zeros; the depth is the number of segments; the plan id is not part of it. A loop pass is a suffix on the block's segment: `3#2.1` is the first child of the second pass of block 3.

`assign_ids(plan.steps())` (also `SequencePlan::step_ids()`) returns `(StepId, &Node)` pairs in document order, a block before its children. A branch numbers its `then` nodes and then its `else` nodes as one run of children. Pass suffixes are never assigned by it, they belong to a run (`StepId::with_pass`).

A `StepId` is a string in JSON; its schema is a string with the pattern `^[1-9][0-9]*(#[1-9][0-9]*)?(\.[1-9][0-9]*(#[1-9][0-9]*)?)*$`. Helpers: `child(n)`, `with_pass(n)`, `depth()`, `parent()`, `segments()`. An empty text, an empty segment, a zero, a leading zero, a bad pass or a character other than digits, `.` and `#` is a `StepIdError`.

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

The ids are `1`, `2`, `2.1` and `2.2`.

## Decisions

1. Revisions. The driver keeps every revision of its plans, keyed by plan id and rev. A revision never changes: adding an id and rev that already exist is an error, and a changed plan is a new rev. A lookup by id gives the latest rev; a lookup by id and rev gives exactly that one. A run names the exact rev it follows (`plan_id`, `plan_rev`) and keeps it when newer revs are added.
2. Approval. A plan can ask for approval itself: `user_confirm` and the like are ordinary steps. A run also has an approval policy, the settings mode (`none`, `at_start`, `per_step_act`, `per_step`). Both exist. The engine applies the policy on the plan and run path, reusing `approve_plan`. This is design only; it is not built yet.
