# Research: Expr evaluator and args_overrides middleware

## R1 — Where does the middleware sit in the pmcp chain?

- **Decision**: it is a `ToolMiddleware` with `priority()` 60. pmcp sorts by priority, lower first; `CoordMiddleware` has the default 50, so `step_turn` finishes before any evaluation.
- **Rationale**: an evaluator (`cel` later) may read results of earlier steps, which only exist after the turn. Source: `pmcp-2.23.0/src/server/tool_middleware.rs`, `priority()` and the chain sort.
- **Alternatives considered**: do it inside `CoordMiddleware` (mixes two jobs; the coordination one is the driver's, the overrides are generic); evaluate in `step_turn` (every driver would have to do it).

## R2 — What do evaluators return?

- **Decision**: `serde_json::Value`. The middleware checks it against the kind: `desktop`, `window`, `element`, `string` need `Value::String`; `bool` needs `Value::Bool`; `json` takes any value. Fit to the argument's own type is left to the step's normal deserialization.
- **Rationale**: step inputs are plain JSON (owner decision); the middleware stays generic.
- **Alternatives considered**: reading the argument's type from the schema (a second source of truth, fragile with `Option` and `anyOf`).

## R3 — Atomicity and the shape of errors

- **Decision**: parse the map, validate all keys, evaluate all, check all kinds, and only then write all values into the args. Any failure returns pmcp's invalid-params error with the argument, scheme and kind. `run_cxt` and `args_overrides` stay in the args.
- **Rationale**: fail closed; the step either sees all overrides or the call never reaches it.
- **Alternatives considered**: skip failing overrides (unsafe); strip `args_overrides` after use (loses the audit trail, no benefit).

## R4 — Where do the argument names come from?

- **Decision**: from the tool's input schema `properties`, minus `run_cxt`. `ArgNames` is a shared cell (`Arc<RwLock<map tool to names>>`). The installer fills it after `build()` from each tool's `metadata().input_schema` (`Server::get_tool(name)` exists in pmcp 2.23).
- **Rationale**: a `ToolMiddleware` must be registered before `build()`, but the tools' schemas exist only after `register()`. Until the cell is filled, or for an unknown tool name, a call with overrides is rejected; a call without overrides is not affected.
- **To check in implementation**: how to list the tool names of a built `Server`; the fallback is for `ErasedDriver` to return the tool infos it registers.
- **Alternatives considered**: a generated list in `#[driver]` (second source of truth, macro work); trusting the caller's keys (unsafe).

## R5 — Registry placement and drivers

- **Decision**: `Driver::expr_registry(&self) -> ExprRegistry` defaults to an empty registry; a driver overrides it. The server merges the registries of all drivers; a scheme claimed twice is a build error.
- **Rationale**: one evaluator per scheme (owner rule); evaluators are the driver's knowledge (xa11y).
- **Alternatives considered**: a global registry via `linkme` (hides ownership, harder to test with fakes).

## R6 — What do the xa11y evaluators produce?

- **Decision**: `xa11y_selector` parses the body with xa11y's selector parser and returns it unchanged; `xa11y_stable_id` returns `[stable_id="<body>"]` with `"` and `\` escaped (rules checked against `xa11y-core` `selector.rs`). Kind must be `element`. They do not touch the accessibility tree.
- **Rationale**: step args are plain selector strings that steps resolve with `Target::resolve`; the evaluator only makes the string.
- **Alternatives considered**: resolve at evaluation and return an id (NodeIdentity is session-only and not serialisable).

## R7 — `cel`, `xa11y_app`, `xa11y_pid`, window and desktop

- **Decision**: not in this mission. ADR 0002 accepts `cel` 0.15.0 but leaves the variables, host functions and limits of `handsfree-cel/1` open. The registry returns "no evaluator for scheme" for them, which rejects the call.
- **Rationale**: scope default; a clean plug-in point is all they need.
