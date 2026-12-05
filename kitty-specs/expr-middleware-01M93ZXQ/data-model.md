# Data Model: Expr evaluator and args_overrides middleware

## DriverHooks (`hf-driver`, built)

| Member | Type | Rule |
|--------|------|------|
| `id` | string | equals `Driver::id()`; a request's `run_cxt.driver_id` selects it |
| `step_turn` | async fn of `Option<Value>` | awaited first |
| `eval_overrides` | optional async fn of `(args, run_cxt)` giving `Result<Value, StepError>` | replaces the args; an error rejects the call |
| `report_progress` | optional fn of `(Option<i8>, Option<String>)` | called with 0 and "step received", "step turn", "step ready" |

## Override (in the call JSON)

`run_cxt.args_overrides`: map from argument name to `Expr {scheme, kind, body}`. Absent, null and empty are the same.

## Override error (new)

An error that names `argument`, `scheme` and `kind` and the reason: unknown key, key `run_cxt`, unsupported scheme, failed evaluation, value that does not fit the kind, malformed Expr.

## Kind check

| kind | accepted value |
|------|----------------|
| `desktop`, `window`, `element`, `string` | JSON string |
| `bool` | JSON boolean |
| `json` | any JSON value |
| other | rejected: unknown kind |

## Schemes of the xa11y driver

| scheme | kind | value | status |
|--------|------|-------|--------|
| `xa11y_selector` | `element` | the body, a valid xa11y selector | planned |
| `xa11y_stable_id` | `element` | `[stable_id="<escaped body>"]` | planned |
| `xa11y_app`, `xa11y_pid`, `cel` | | | follow-up |

## State and transitions

None; each call is independent.
