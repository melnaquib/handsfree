# Contract: a driver's eval_overrides

`eval_overrides(args: Value, run_cxt: Option<Value>) -> Result<Value, StepError>` returns the args the step runs with.

1. `run_cxt` missing, null, or without `args_overrides`, or the map null or empty: return `args` as they are.
2. Parse `args_overrides` as a map of `Expr` (`deny_unknown_fields`); failure is an error with the serde message.
3. Every key must be an argument of the step and not `run_cxt` (who checks this is open, research R4).
4. For each key in order: find the evaluation of `scheme` (none: error naming the scheme), evaluate, check the value against `kind`.
5. Only if all succeeded: return a copy of `args` with `args[key] = value` for every key. `run_cxt` stays as it came.
6. On any error return `Err`; the middleware rejects the call before the step and leaves its args untouched. The error names argument, scheme and kind.

An evaluation never acts on the desktop; it computes a value. Schemes of the xa11y driver in this mission: `xa11y_selector`, `xa11y_stable_id` (kind `element`).
