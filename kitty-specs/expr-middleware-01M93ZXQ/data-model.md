# Data Model: Expr evaluator and args_overrides middleware

## ExprEvaluator (`hf-driver`)

| Member | Type | Rule |
|--------|------|------|
| `evaluate(&self, expr: &Expr)` | async, `Result<Value, EvalError>` | pure for the xa11y schemes; the scheme of `expr` is the one the evaluator was registered for |

`EvalError`: `UnknownScheme(scheme)`, `UnsupportedKind{scheme, kind}`, `Failed{scheme, message}`.

## ExprRegistry (`hf-driver`)

| Member | Rule |
|--------|------|
| `register(scheme, Arc<dyn ExprEvaluator>)` | error if the scheme already has an evaluator |
| `get(scheme)` | `Option`; the middleware turns `None` into `UnknownScheme` |
| `merge(other)` | error on a scheme in both |

## ArgNames (`hf-driver`)

Shared cell: tool name to set of argument names (the input schema's `properties` minus `run_cxt`). Filled by the installer after the server is built.

## Override (in the call JSON, from the prerequisite mission)

`run_cxt.args_overrides`: map from argument name to `Expr {scheme, kind, body}`. Absent, null and empty are the same.

## Kind check

| kind | accepted value |
|------|----------------|
| `desktop`, `window`, `element`, `string` | JSON string |
| `bool` | JSON boolean |
| `json` | any JSON value |
| anything else | rejected: unknown kind |

## State and transitions

None; each call is independent.
