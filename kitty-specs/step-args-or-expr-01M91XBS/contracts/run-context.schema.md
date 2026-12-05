# Contract: `run_cxt` in a step's tool schema

For every step tool:

- `properties` lists the step's arguments in declaration order and `run_cxt` last.
- `required` never contains `run_cxt`.
- `run_cxt` is an object with required `driver_id`, `plan_id`, `run_id`, `step_id` (strings) and optional `args_overrides`.
- `args_overrides` is an object whose values are `Expr` objects `{scheme, kind, body}` (`additionalProperties` is the `Expr` schema). Its description reads: "Argument name to Expr; replaces that argument. Ignored until the middleware that evaluates it exists."
- `Expr` has `additionalProperties: false`, and `kind` has a description listing `element`, `window`, `string`, `bool`, `json`.

Example call (the override is ignored for now):

```json
{"root": "...", "depth": 3,
 "run_cxt": {"driver_id": "a11y", "plan_id": "p1", "run_id": "r1", "step_id": "s2",
             "args_overrides": {"depth": {"scheme": "cel", "kind": "json", "body": "steps.s1.tabs"}}}}
```
