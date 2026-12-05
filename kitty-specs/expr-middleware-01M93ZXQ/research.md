# Research: Expr evaluator and args_overrides middleware

## R1 — Where is evaluation? (decided, built)

- **Decision**: in the driver. `Driver::eval_overrides(args, run_cxt) -> Result<Value, StepError>` is awaited by the single `CoordMiddleware` after `step_turn`; the default returns the args as they are.
- **Rationale**: owner design; the driver knows its schemes (xa11y), the middleware stays generic.
- **Alternatives considered (dropped)**: an evaluator registry with one trait per scheme and a separate override middleware (the earlier plan).

## R2 — How is the driver found? (decided, built)

- **Decision**: by `run_cxt.driver_id`, which must equal `Driver::id()` (`xa11y` for the accessibility driver). A call without `run_cxt` or with an unknown id is not coordinated.
- **Rationale**: owner answers; one middleware serves many drivers.

## R3 — What does an evaluation return, and what is checked?

- **Decision**: a JSON value. `desktop`, `window`, `element`, `string` need a JSON string; `bool` a boolean; `json` anything. Fit to the argument's own type is left to the step's deserialization.
- **Rationale**: step inputs are plain JSON; the check stays generic.
- **Atomicity**: parse the map, validate all keys, evaluate all, check all kinds, and only then write the values into a copy of the args; any failure returns an error and the args stay as they came.

## R4 — Who validates keys, and where do argument names come from? (OPEN)

- **Status**: deferred decision, marker in the spec.
- **Source of names**: the tool's input schema `properties` minus `run_cxt`. `eval_overrides` gets only `args` and `run_cxt` today, not the tool name.
- **Option A**: a shared helper in `hf-driver` (`check_override_keys(names, overrides)` plus the kind check) that a driver calls from `eval_overrides`. Cheap; every driver must remember to call it; the names must reach the hook.
- **Option B**: a driver-level `eval_expr(expr) -> Value` hook; the middleware does the generic mechanics (key check, kind check, all or none), because it has the tool name. One place for the rules; changes the hooks built in the first slice.
- **Until decided**: WP01 evaluates and checks kinds with no key check; WP02 adds keys after the owner picks.

## R5 — What do the xa11y schemes produce?

- **Decision**: `xa11y_selector` parses the body with xa11y's selector parser and returns it unchanged; `xa11y_stable_id` returns `[stable_id="<body>"]` with `"` and `\` escaped (rules checked against `xa11y-core` `selector.rs`). Kind must be `element`. They do not touch the accessibility tree.
- **Rationale**: `Target` args are plain selector strings that steps resolve; NodeIdentity is session-only and not serialisable.

## R6 — Not in this mission

`cel` (ADR 0002 accepts `cel` 0.15.0 but leaves variables, host functions and limits open), `xa11y_app`, `xa11y_pid`, kinds `window` and `desktop`, batch steps, the 5 s `step_turn` stub, the `report_progress` stub, removing `OrExpr`. An unsupported scheme makes `eval_overrides` fail, which rejects the call.
