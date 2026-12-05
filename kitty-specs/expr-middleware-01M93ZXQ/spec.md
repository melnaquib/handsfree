# Mission Specification: Expr evaluator and args_overrides middleware

**Mission Branch**: `feat/expr-middleware`  
**Created**: 2026-12-05  
**Status**: Draft, first slice built  
**Input**: User description: "Expr evaluator and args_overrides middleware. Bead hf-coy.5, after hf-coy.4."

## Domain Language

- **Step**: a driver method tagged `step_read` or `step_act`. It takes one `<Step>StepInput` struct of plain JSON types and returns a `<Step>StepOutput`.
- **Argument**: a field of a step's input struct, except `run_cxt`.
- **Expr**: `{scheme, kind, body}`. The scheme says who evaluates `body`; the kind says what comes out.
- **Scheme**: names one way to evaluate a body: `xa11y_selector`, `xa11y_stable_id`, `xa11y_app`, `xa11y_pid`, `cel`.
- **Kind**: `desktop`, `window`, `element` (a place in the accessibility tree; the root is implied by the kind) or `string`, `bool`, `json` (a plain value). It stays a `String`.
- **Argument override**: an `Expr` in `run_cxt.args_overrides`, keyed by argument name. Its value replaces that argument.
- **Coordination middleware** (`CoordMiddleware`): the one pmcp tool middleware of the whole server. It holds the hooks of every driver.
- **Driver hooks** (`DriverHooks`): what a driver gives the middleware: its `id`, `step_turn`, `eval_overrides` and `report_progress`.
- **Driver id**: `Driver::id()`; the accessibility driver's id is `xa11y`. A plan's `run_cxt.driver_id` must equal it.
- **Avoid**: "parameter" or "arg" for argument; "expression" for Expr; `OrExpr` and `PlanExpr` anywhere; "evaluator registry" (there is none).

## Prerequisite

Mission `step-args-or-expr-01M91XBS` (bead hf-coy.4) is merged into `main`; this branch is rebased on it. It gave `RunContext.args_overrides: Option<BTreeMap<String, Expr>>`, the `step_input` macro and `Target` as a plain xa11y selector string.

## Built design (first slice, done)

The owner changed the design while this mission was planned; the documents now match the code.

- One `CoordMiddleware` for the server holds the `DriverHooks` of every driver (`Driver::coord_hooks() -> Option<DriverHooks>`); `build_handeye_server` collects them.
- For a call, the driver is found by `run_cxt.driver_id`. The middleware runs: `report_progress(0, "step received")`, the driver's `step_turn(run_cxt)`, `report_progress(0, "step turn")`, `args = driver.eval_overrides(args, run_cxt)`, `report_progress(0, "step ready")`.
- `eval_overrides` defaults to returning the args as they are. An error rejects the call before the step runs and leaves the args untouched.
- A call without `run_cxt`, or one that names an unknown driver, is not coordinated: it goes through untouched.
- The `Driver` trait gained `id()`, `descr()` and `report_progress(Option<i8>, Option<String>)` (an empty stub).
- The accessibility driver: id `xa11y`; `step_turn` sleeps 5 s for now; `eval_overrides` and `report_progress` are the defaults.
- There is no evaluator registry and no per-scheme evaluator trait: the driver owns override evaluation inside `eval_overrides`.
- Built in commits `dce0dde` (progress, `step_turn`, then `eval_overrides`), `75bedfd` (one middleware for all drivers, found by `run_cxt.driver_id`; ADR 0007 and `docs/drivers/architecture.md` updated) and `2db006c` (cleanup). Tests: `crates/hf-driver/src/coord_middleware_tests.rs`, `crates/hf-driver-a11y/tests/coord_hooks.rs`.

What remains is the driver side: a real `eval_overrides` for the accessibility driver, validation of keys and values, and the xa11y evaluations.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - An override replaces an argument before the step runs (Priority: P1)

A plan runner calls an `xa11y` step with `run_cxt.driver_id` equal to `xa11y` and `args_overrides` holding an Expr for one argument. The driver's `eval_overrides` evaluates it and the step runs with the computed value.

**Why this priority**: it is the point of hf-coy.4 and hf-coy.5; without it overrides are dead data.

**Independent Test**: call a step through a real pmcp server with an override for one argument and check the value the step received.

**Acceptance Scenarios**:

1. **Given** a step with a `target` argument and an override for `target` with scheme `xa11y_stable_id`, kind `element`, **When** the call is made with `target` equal to `button`, **Then** the step runs with `target` equal to the produced `[stable_id="..."]` selector.
2. **Given** a call without `args_overrides`, or with an empty map, **When** it is made, **Then** the arguments reach the step unchanged.
3. **Given** two overrides in one call, **When** both succeed, **Then** both arguments are replaced.
4. **Given** a call without `run_cxt`, or with a `driver_id` no driver has, **When** it is made, **Then** nothing is coordinated and the arguments are untouched.

---

### User Story 2 - A bad override is rejected with a clear error (Priority: P1)

An override cannot be applied: its key is not an argument of the step, its key is `run_cxt`, its scheme is not supported by the driver, its evaluation fails, or its value does not fit its kind.

**Why this priority**: an unapproved action is the costliest failure; a skipped override would run the step with arguments the plan did not mean.

**Independent Test**: send each bad override and check that the call fails before the step runs, with an error naming the argument, scheme and kind.

**Acceptance Scenarios**:

1. **Given** a key that is not a property of the step's input schema, **When** the call is made, **Then** it is rejected and the error names the key and lists the valid arguments.
2. **Given** the key `run_cxt`, **When** the call is made, **Then** it is rejected.
3. **Given** a scheme the driver does not evaluate (for example `cel` for now), **When** the call is made, **Then** it is rejected and the error names the scheme.
4. **Given** one valid override and one that fails, **When** the call is made, **Then** the call fails and no argument is changed.
5. **Given** a value that does not fit its kind (a number for `string`, a string for `bool`), **When** the call is made, **Then** it is rejected and the error names the kind.

---

### User Story 3 - xa11y selectors and stable ids become a target string (Priority: P2)

A plan names an element with scheme `xa11y_selector` or `xa11y_stable_id`, kind `element`. The driver produces the selector string that the step passes to xa11y.

**Why this priority**: they are the first real evaluations.

**Independent Test**: evaluate the Exprs with no accessibility tree and check the produced string.

**Acceptance Scenarios**:

1. **Given** `xa11y_selector`, kind `element`, body `button[name="OK"]`, **When** evaluated, **Then** the value is that string, a valid xa11y selector.
2. **Given** `xa11y_stable_id`, kind `element`, body `abc"1`, **When** evaluated, **Then** the value is `[stable_id="abc\"1"]` with the body escaped.
3. **Given** an unparsable selector body, **When** evaluated, **Then** it fails with the parse message.
4. **Given** these schemes with a kind that is not `element` (`bool`, `window`, `desktop`), **When** evaluated, **Then** it fails as unsupported.

---

### Edge Cases

- `args_overrides` is `null`, absent or empty: nothing happens.
- `run_cxt` is not an object: the driver is not found, so nothing is coordinated; the step's own deserialization reports it.
- `args_overrides` is not a map of Exprs (a member missing, an extra member): rejected with the serde message.
- The caller also sent the overridden argument: the override wins.
- An override evaluates to JSON `null` for an optional argument: the argument becomes `null`.
- `step_turn` takes 5 s for now; every coordinated call pays it until the owner replaces the stub.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | One coordination middleware | As a server builder, I want one `CoordMiddleware` holding the hooks of every driver, found by `run_cxt.driver_id`, so that drivers do not each install a middleware. | High | Done (75bedfd) |
| FR-002 | Driver hooks and identity | As a driver author, I want `Driver::coord_hooks`, `id`, `descr`, `report_progress`, `step_turn` and `eval_overrides` so that a driver plugs into the middleware. | High | Done (dce0dde, 75bedfd) |
| FR-003 | Call sequence | As a plan runner, I want progress, `step_turn`, `eval_overrides`, progress, in that order, with an `eval_overrides` error rejecting the call before the step. | High | Done (dce0dde) |
| FR-004 | Uncoordinated calls | As a caller, I want a call without `run_cxt` or naming an unknown driver to go through untouched. | High | Done (75bedfd) |
| FR-005 | Docs of the call flow | As a reader, I want ADR 0007 and `docs/drivers/architecture.md` to describe the hooks and the call flow. | Medium | Done (75bedfd) |
| FR-006 | Override evaluation in the xa11y driver | As a plan runner, I want the xa11y driver's `eval_overrides` to read `run_cxt.args_overrides`, evaluate each `Expr` by its scheme and replace the arguments, all or none. | High | Open |
| FR-007 | Key validation | As a caller, I want an override key that is not an argument of the step, or is `run_cxt`, rejected, with the valid arguments listed. | High | Open [NEEDS CLARIFICATION: who validates and where the argument names come from] <!-- decision_id: 01M944TSZBXS4S0KZWJCQ442XT --> |
| FR-008 | Value check by kind | As a plan author, I want the value checked against the kind: `desktop`, `window`, `element`, `string` need a JSON string; `bool` a boolean; `json` anything. | Medium | Open |
| FR-009 | Clear errors, fail closed | As a caller, I want every rejection to name the argument, scheme and kind, and to leave the args untouched and the step not run. | High | Open |
| FR-010 | xa11y_selector | As a plan author, I want scheme `xa11y_selector`, kind `element`, to produce the body as an xa11y selector string, parsed to prove it valid. | Medium | Open |
| FR-011 | xa11y_stable_id | As a plan author, I want scheme `xa11y_stable_id`, kind `element`, to produce `[stable_id="<body>"]` with the body escaped. | Medium | Open |
| FR-012 | Docs match behaviour | As a reader, I want `docs/drivers/step-macros.md` and the step docs to say that overrides are applied, which schemes exist and which are follow-ups. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | No regression | All existing tests of `hf-core`, `hf-driver`, `hf-driver-macros`, `hf-driver-a11y` and `hf-handeye-core` pass after each change. | Reliability | High | Open |
| NFR-002 | Tested through a server | Every error case of User Story 2 has a test, and the overrides are tested through a real pmcp server. | Reliability | High | Open |
| NFR-003 | Platform neutral core | `hf-driver` has no xa11y dependency; only `hf-driver-a11y` uses xa11y. | Maintainability | Medium | Open |
| NFR-004 | No panics | No `unwrap` or `expect` outside test code in new code. | Reliability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Step inputs stay plain | Step inputs keep plain JSON types. No `OrExpr`, no `PlanExpr`, no wire marker. | Technical | High | Open |
| C-002 | Follow-ups | `cel`, `xa11y_app`, `xa11y_pid`, kinds `window` and `desktop` for the xa11y schemes, the batch steps `nodes_trees` and `nodes_infos`, replacing the 5 s `step_turn` stub and the `report_progress` stub, and removing the unused `hf_core::OrExpr` are follow-ups, not planned here. | Scope | High | Open |
| C-003 | No element lookup | An element-kind evaluation does not check that the element exists; the step resolves the string through xa11y. | Technical | High | Open |
| C-004 | Driver owns evaluation | There is no evaluator registry and no per-scheme trait; the driver evaluates inside `eval_overrides`. | Technical | High | Open |
| C-005 | Kind stays a string | `Expr.kind` stays a `String`. | Technical | High | Open |
| C-006 | Branch | The work lands on `feat/expr-middleware`. The owner merges it locally; no pull request. | Process | Medium | Open |

### Key Entities

- **CoordMiddleware**, **DriverHooks**: the server's single middleware and what a driver gives it.
- **eval_overrides**: the driver hook that turns the call's args and `run_cxt` into the args the step runs with.
- **Step argument names**: the properties of the tool's input schema, minus `run_cxt`.

## Assumptions

- Decisions in the ledger: scope; driver id `xa11y`; uncoordinated calls; the built design (supersedes the earlier decisions on placement, order, registry and a separate middleware); the override wins over a sent value; fail closed and all or none; kinds checked as listed; `cel` deferred; element evaluations only produce a string.
- Kinds `window` and `desktop` with the xa11y schemes are rejected as unsupported until the open question is answered. [NEEDS CLARIFICATION: which selector an xa11y evaluation produces for kind `window` and kind `desktop`; depends on the root the steps call `locator` on] <!-- decision_id: 01M9400TJGWR2G57GY7T35Y3BM -->
- The `cel` scheme needs the shapes of its variables and a snapshot of earlier step outputs. [NEEDS CLARIFICATION: variables and step-output snapshot for `cel`; follow-up mission] <!-- decision_id: 01M9400XPR6SWFE8X6TKAB92XE -->

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a test through a real pmcp server, a step receives the evaluated value in 100% of the override cases of User Story 1.
- **SC-002**: 100% of the rejection cases of User Story 2 fail the call before the step runs, with an error that names the argument.
- **SC-003**: Without `args_overrides`, the tool's arguments are byte-for-byte unchanged in every test.
- **SC-004**: Zero `OrExpr` or `PlanExpr` mentions in the new code.
