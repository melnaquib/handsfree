# Mission Specification: Expr evaluator and args_overrides middleware

**Mission Branch**: `feat/expr-middleware`  
**Created**: 2026-12-05  
**Status**: Draft  
**Input**: User description: "Expr evaluator and args_overrides middleware. Bead hf-coy.5, after hf-coy.4."

## Domain Language

- **Step**: a driver method tagged `step_read` or `step_act`. It takes one `<Step>StepInput` struct of plain JSON types and returns a `<Step>StepOutput`.
- **Argument**: a field of a step's input struct, except `run_cxt`.
- **Expr**: `{scheme, kind, body}`. The scheme says who evaluates `body`; the kind says what comes out.
- **Scheme**: names one evaluator: `xa11y_selector`, `xa11y_stable_id`, `xa11y_app`, `xa11y_pid`, `cel`.
- **Kind**: `desktop`, `window`, `element` (a place in the accessibility tree; the root is implied by the kind) or `string`, `bool`, `json` (a plain value). It stays a `String`.
- **Evaluator**: the code for one scheme. It turns an `Expr` into a JSON value.
- **Evaluator registry**: the map from scheme to evaluator, one evaluator per scheme.
- **Argument override**: an `Expr` in `run_cxt.args_overrides`, keyed by argument name. Its value replaces that argument.
- **Override middleware**: the pmcp tool middleware that evaluates the overrides and replaces the arguments before the step reads its input.
- **Avoid**: "parameter" or "arg" for argument; "expression" for Expr; `OrExpr` and `PlanExpr` anywhere.

## Prerequisite

Mission `step-args-or-expr-01M91XBS` (bead hf-coy.4, branch `feat/step-args-or-expr`) must be merged first. It adds `RunContext.args_overrides: Option<BTreeMap<String, Expr>>`, the `step_input` macro (which adds `run_cxt` last to every step input) and makes `Target` a plain xa11y selector string. This mission reads those and changes none of them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - An override replaces an argument before the step runs (Priority: P1)

A plan runner calls a step with `run_cxt.args_overrides` holding an Expr for one argument, for example `depth` with scheme `cel`, kind `json`. The middleware evaluates it and the step runs with the computed value. This is what the step docs already promise.

**Why this priority**: it is the whole point of hf-coy.4 and hf-coy.5; without it overrides are dead data.

**Independent Test**: register a fake evaluator for a scheme, call a step through a real pmcp server with an override for one argument, and check the value the step received.

**Acceptance Scenarios**:

1. **Given** a step with `depth` and an override for `depth` with a registered fake scheme returning `3`, **When** the call is made with `depth` equal to 1, **Then** the step runs with `depth` equal to 3.
2. **Given** a call without `args_overrides`, or with an empty map, **When** it is made, **Then** the arguments reach the step unchanged and no evaluator runs.
3. **Given** two overrides in one call, **When** both succeed, **Then** both arguments are replaced.
4. **Given** the middleware and `CoordMiddleware` on one server, **When** a call is made, **Then** `step_turn` finishes before any evaluator runs.

---

### User Story 2 - A bad override is rejected with a clear error (Priority: P1)

A caller sends an override that cannot be applied: its key is not an argument of the step, its key is `run_cxt`, its scheme has no evaluator, its evaluator fails, or its value does not match its kind.

**Why this priority**: an unapproved action is the costliest failure; a skipped override would run the step with arguments the plan did not mean.

**Independent Test**: send each bad override and check that the call fails with an invalid-params error naming the argument, and that the step did not run.

**Acceptance Scenarios**:

1. **Given** an override key that is not a property of the step's input schema, **When** the call is made, **Then** it is rejected and the error names the key and lists the valid arguments.
2. **Given** an override with the key `run_cxt`, **When** the call is made, **Then** it is rejected.
3. **Given** an Expr with a scheme that has no evaluator (for example `cel` before the follow-up), **When** the call is made, **Then** it is rejected and the error names the scheme.
4. **Given** one valid override and one that fails, **When** the call is made, **Then** the call fails and no argument is changed.
5. **Given** an evaluator that returns a number for kind `string` or `bool`, **When** the call is made, **Then** it is rejected and the error names the kind.

---

### User Story 3 - xa11y selectors and stable ids become a target string (Priority: P2)

A plan names an element with scheme `xa11y_selector` or `xa11y_stable_id` and kind `element`. The evaluator produces the selector string that the step passes to xa11y.

**Why this priority**: it gives the first real evaluators, so the accessibility driver can use overrides for its `Target` arguments.

**Independent Test**: evaluate the Exprs with no accessibility tree; check the produced string; then call a step with an override through the a11y driver's server.

**Acceptance Scenarios**:

1. **Given** `xa11y_selector` with kind `element` and body `button[name="OK"]`, **When** it is evaluated, **Then** the value is the string `button[name="OK"]`, a valid xa11y selector.
2. **Given** `xa11y_stable_id` with kind `element` and body `abc"1`, **When** it is evaluated, **Then** the value is `[stable_id="abc\"1"]` with the body escaped.
3. **Given** a selector body that xa11y cannot parse, **When** it is evaluated, **Then** the evaluator fails with the parse message.
4. **Given** these schemes with a kind that is not an element kind (for example `bool`), **When** evaluated, **Then** the evaluator fails.
5. **Given** the a11y driver on a server, **When** a step call has an override for its target, **Then** the step receives the produced selector string.

---

### Edge Cases

- `args_overrides` is `null`, absent or empty: nothing happens.
- `run_cxt` is absent or null, or is not an object: nothing happens; the step's own deserialization reports a malformed `run_cxt`.
- `args_overrides` is present but not a map of Exprs (a member missing, an extra member): rejected as invalid params with the serde message.
- The caller also sent the overridden argument: the override wins.
- An override returns JSON `null` for an optional argument: the argument becomes `null`.
- Two overrides depend on each other: not possible; each is evaluated alone.
- An evaluator runs long: a limit is not set here (see Constraints); the evaluators of this mission are pure and fast.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Evaluator trait | As a driver author, I want an `ExprEvaluator` trait that turns an `Expr` into a JSON value (async, fallible) so that each scheme has one place for its code. | High | Open |
| FR-002 | Evaluator registry | As a server builder, I want a registry with one evaluator per scheme, so that registering a second evaluator for a scheme fails and a lookup of an unknown scheme gives a clear error. | High | Open |
| FR-003 | Override middleware | As a plan runner, I want a middleware that reads `run_cxt.args_overrides` from the call's JSON, evaluates each `Expr` and replaces the matching argument before the step reads its input. | High | Open |
| FR-004 | Runs after coordination | As a plan runner, I want the middleware to run after `CoordMiddleware`, so that `step_turn` has finished before any evaluation. | High | Open |
| FR-005 | Key validation | As a caller, I want an override key that is not an argument of the step, or is `run_cxt`, rejected, with the valid arguments listed. The argument names come from the tool's input schema. | High | Open |
| FR-006 | Fail closed, all or none | As a plan runner, I want the call to fail, with no argument changed and the step not run, when any override fails (unknown scheme, evaluator error, kind mismatch). | High | Open |
| FR-007 | Kind check | As a plan author, I want the value checked against the kind: `desktop`, `window`, `element`, `string` need a JSON string; `bool` needs a boolean; `json` accepts any value. | Medium | Open |
| FR-008 | Clear errors | As a caller, I want every rejection to be an invalid-params error that names the argument, scheme and kind involved. | Medium | Open |
| FR-009 | Empty means none | As a caller, I want an absent, null or empty `args_overrides` to leave the arguments untouched and run no evaluator. | Medium | Open |
| FR-010 | xa11y_selector evaluator | As a plan author, I want scheme `xa11y_selector`, kinds `element`, to produce the body as an xa11y selector string, parsed to prove it is valid. | Medium | Open |
| FR-011 | xa11y_stable_id evaluator | As a plan author, I want scheme `xa11y_stable_id`, kind `element`, to produce `[stable_id="<body>"]` with the body escaped. | Medium | Open |
| FR-012 | Installed by the a11y driver | As a driver user, I want the a11y driver to supply its registry with the two xa11y evaluators and the server to install the override middleware next to the coordination middleware. | Medium | Open |
| FR-013 | Docs match behaviour | As a reader, I want `docs/drivers/step-macros.md` and the step docs to say that overrides are applied, which schemes exist, and which are not built yet. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | No regression | All existing tests of `hf-core`, `hf-driver`, `hf-driver-macros` and `hf-driver-a11y` pass after the change. | Reliability | High | Open |
| NFR-002 | Tested through a server | The middleware is tested with unit tests and with calls through a real pmcp server; every error case of User Story 2 has a test. | Reliability | High | Open |
| NFR-003 | Platform neutral core | The evaluator trait, registry and middleware compile with no xa11y dependency; only `hf-driver-a11y` uses xa11y. | Maintainability | Medium | Open |
| NFR-004 | No panics | No `unwrap` or `expect` outside test code in the new code. | Reliability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Step inputs stay plain | Step inputs keep plain JSON types. There is no `OrExpr`, no `PlanExpr` and no wire marker. | Technical | High | Open |
| C-002 | Out of scope | The `cel` scheme, `xa11y_app`, `xa11y_pid`, the kinds `window` and `desktop` for xa11y schemes, and the batch steps `nodes_trees` and `nodes_infos` are follow-up work. | Scope | High | Open |
| C-003 | No element lookup | An element-kind evaluator does not check that the element exists. The step resolves the string through xa11y. | Technical | High | Open |
| C-004 | One evaluator per scheme | A scheme has exactly one evaluator in a registry. | Technical | Medium | Open |
| C-005 | Branch | The work lands on `feat/expr-middleware`. The owner merges it locally; there is no pull request. | Process | Medium | Open |
| C-006 | No evaluator limits yet | A timeout or cost limit for evaluators is not set; it comes with `cel`, which has no runtime cost limit (ADR 0002). | Scope | Low | Open |

### Key Entities

- **ExprEvaluator**: one scheme's code, `Expr` in, JSON value out.
- **ExprRegistry**: scheme to evaluator, one each.
- **ArgsOverridesMiddleware**: reads, validates, evaluates and replaces.
- **Step argument names**: the properties of the tool's input schema, minus `run_cxt`.

## Assumptions

- Mission step-args-or-expr is merged before implementation starts; this mission's specs can be written before.
- Decisions recorded in the ledger: scope; placement in `hf-driver` (xa11y evaluators in `hf-driver-a11y`); middleware runs after `CoordMiddleware`; the override wins over a sent value; fail closed and all or none; argument names from the tool schema; kinds checked as listed; `cel` deferred; element evaluators only produce a string.
- `kind` `window` and `desktop` with the xa11y schemes are rejected as unsupported until the open question below is answered. [NEEDS CLARIFICATION: which selector an xa11y evaluator produces for kind `window` and kind `desktop`; depends on the root the steps call `locator` on (hf-coy.4 WP03).] <!-- decision_id: 01M9400TJGWR2G57GY7T35Y3BM -->
- The `cel` scheme needs the shapes of its variables and a snapshot of earlier step outputs. [NEEDS CLARIFICATION: variables and step-output snapshot for `cel`; follow-up mission.] <!-- decision_id: 01M9400XPR6SWFE8X6TKAB92XE -->

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a test through a real pmcp server, a step receives the evaluated value in 100% of the override cases listed in User Story 1.
- **SC-002**: 100% of the rejection cases in User Story 2 fail the call before the step runs, with an error that names the argument.
- **SC-003**: With no `args_overrides`, the tool's arguments are byte-for-byte unchanged in every middleware test.
- **SC-004**: Zero `OrExpr` or `PlanExpr` mentions in the new code.
