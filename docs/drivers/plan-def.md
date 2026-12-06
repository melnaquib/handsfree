# Plan definition

Status: draft

The data types of a plan as it is stored, in `hf-driver` (`plan_def.rs`). They are JSON-serializable (serde) and describe themselves with a JSON Schema (schemars: `schemars::schema_for!(PlanDef)`).

**These types are not loadable yet.** There is no conversion into a `Plan`, no `from_def`, and the `Plan`, `Run` and `SequencePlan` types and the `plan`, `run` and `plan_and_run` tools do not read them. A step's `method` and `args` are reference only.

## `PlanDef`

`{id, rev, name, descr, steps}`: `rev` is a number that grows each time the definition changes; `steps` is a list of nodes. Unknown members are errors.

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

`assign_ids(&plan)` (also `PlanDef::step_ids()`) returns `(StepId, &Node)` pairs in document order, a block before its children. A branch numbers its `then` nodes and then its `else` nodes as one run of children. Pass suffixes are never assigned by it, they belong to a run (`StepId::with_pass`).

A `StepId` is a string in JSON; its schema is a string with the pattern `^[1-9][0-9]*(#[1-9][0-9]*)?(\.[1-9][0-9]*(#[1-9][0-9]*)?)*$`. Helpers: `child(n)`, `with_pass(n)`, `depth()`, `parent()`, `segments()`. An empty text, an empty segment, a zero, a leading zero, a bad pass or a character other than digits, `.` and `#` is a `StepIdError`.

## Example

```json
{
  "id": "demo", "rev": 1, "name": "Demo",
  "steps": [
    { "kind": "step", "title": "open", "method": "launch_program", "args": { "program": "gedit" }, "approval": "ask" },
    { "kind": "branch", "cond": { "scheme": "cel", "kind": "bool", "body": "ready" },
      "then": [ { "kind": "step", "title": "go" } ],
      "else": [ { "kind": "step", "title": "wait" } ] }
  ]
}
```

The ids are `1`, `2`, `2.1` and `2.2`.
