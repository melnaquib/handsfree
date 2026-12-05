# Data Model: Step arguments accept a value or an Expr

## Expr (`hf-core`, unchanged shape)

| Field | Type | Rule |
|-------|------|------|
| `scheme` | string | who evaluates `body`: `xa11y_stable_id`, `xa11y_selector`, `cel` |
| `kind` | string | what comes out: `element`, `window`, `string`, `bool`, `json` (documented, not enforced) |
| `body` | string | read according to `scheme` |

All three are required; any other member is rejected.

## RunContext (`hf-core`)

| Field | Type | Rule |
|-------|------|------|
| `driver_id`, `plan_id`, `run_id`, `step_id` | string | unchanged, required |
| `args_overrides` | optional map string → Expr | NEW. Key is an argument name. Absent and empty are the same. Ignored by steps until the middleware exists |

## Step input (macro output)

An input struct is its author's fields followed by one added field:

| Field | Type | Rule |
|-------|------|------|
| *author fields* | any | plain types, `Option<T>` for optional arguments |
| `run_cxt` | `Option<RunContext>` | added by `step_input`, always last; the author must not declare it |
| `ARG_NAMES` (associated const) | `&[&str]` | names of the author's fields, in order; not on the wire |

## Target (`hf-driver-a11y`)

`Element(Box<Element>)` (in-process) or `Id(String)` (read from a JSON string). Its schema is a string.

## State and transitions

None. No lifecycle or event is added.
