# Mission Specification: Step arguments accept a value or an Expr

**Mission Branch**: `feat/step-args-or-expr`  
**Created**: 2026-12-05  
**Status**: Draft  
**Input**: User description: "Step arguments accept either a value or an Expr (OrExpr) in step method signatures. Bead hf-coy.4."

## Domain Language

- **Step**: a driver method tagged `step_read` or `step_act`. It takes one `<Step>StepInput` struct and returns a `<Step>StepOutput`.
- **Argument**: a field of a step's input struct, except `run_cxt`.
- **Expr**: a reference `{scheme, kind, body}` that something other than the step evaluates to a value. This is the only expression type; there is no second one for plans.
- **Argument override**: an `Expr` given for one argument by name. When it is evaluated, its value replaces that argument before the step's input is read.
- **Avoid**: "parameter" and "arg" as synonyms for argument; "expression" for Expr; `OrExpr` and `PlanExpr` for anything in a step input.

## Design Decision (recorded)

The owner chose an override map over wrapping every argument. A step's input keeps plain argument types. The run context carries a map from argument name to `Expr`. A middleware, built in a later mission, evaluates the map and replaces the arguments before the input is read. Until then, a step ignores the map and runs with the arguments as sent. There is no marker and no second Expr type.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Replace any argument with an Expr (Priority: P1)

A plan author or MCP caller calls a driver step with a run context that includes `args_overrides`: a map from argument name to Expr, for example `depth` set to an Expr that computes it from an earlier step's output. The published schema says so, and the step docs are true for every argument.

**Why this priority**: the step docs already promise "All Function arguments are Replaceable with Expr", but only the element target accepts an Expr today.

**Independent Test**: read a step's tool schema, then call the step with a non-empty `args_overrides`.

**Acceptance Scenarios**:

1. **Given** a step with a `depth` argument, **When** the caller sends `depth` as `3` and no overrides, **Then** the step runs with `depth` equal to 3.
2. **Given** the same step, **When** the caller sends `run_cxt` with `args_overrides` holding an Expr for `depth`, **Then** the step ignores the override and runs with `depth` as sent in the call, because the middleware that evaluates overrides does not exist yet.
3. **Given** any step, **When** its tool schema is read, **Then** `run_cxt` is the last property and its `args_overrides` entry is described as "argument name to Expr; replaces that argument".

---

### User Story 2 - Step authors write only the real arguments (Priority: P1)

A step author declares an input struct with plain argument types and the `step_read_input` or `step_act_input` tag. They do not write `run_cxt`.

**Why this priority**: it keeps step bodies and tests simple, and it keeps the `run_cxt` rule in one place.

**Independent Test**: declare a step input with plain fields and check the tool schema.

**Acceptance Scenarios**:

1. **Given** an input struct with plain fields, **When** it is tagged, **Then** the tool schema lists the fields followed by `run_cxt` as the last property.
2. **Given** an input struct that already declares `run_cxt`, **When** it is tagged, **Then** compilation fails with a message that names the struct and the field.
3. **Given** the step body, **When** it runs, **Then** it receives plain values and never an Expr.

---

### User Story 3 - An element target is a plain string (Priority: P2)

The element argument of a step (`Target`) is a plain string, like every other argument, and can be replaced with an argument override.

**Why this priority**: `Target` is the one argument that today is an Expr only; it must follow the same rule as all others.

**Independent Test**: call a step with a string target, then with an override for the target.

**Acceptance Scenarios**:

1. **Given** a step that acts on an element, **When** the caller sends the target as a string, **Then** the step accepts it.
2. **Given** the same step, **When** the caller sends an override for the target, **Then** the step ignores the override and runs with the target as sent.
3. **Given** a target string, **When** the step runs, **Then** the step finds the element by calling xa11y with that string; the step argument itself is only JSON, never an element handle.

---

### Edge Cases

- `args_overrides` is present but empty: treated as absent; the step runs.
- An override has an Expr with a missing member (`scheme`, `kind` or `body`): the call is rejected as an invalid argument.
- Several overrides in one call: all are ignored until the middleware exists.
- A step input with no arguments except `run_cxt`: it still gets `run_cxt` last.
- A caller sends an Expr as a direct argument value, not through the map: rejected as an invalid argument. Only the map carries Exprs.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | One shared input macro | As a driver author, I want `step_read_input` and `step_act_input` to both call one new macro `step_input` so that the input rules exist in one place. | High | Open |
| FR-002 | run_cxt added automatically | As a step author, I want `run_cxt: Option<RunContext>` added as the last field of every tagged input so that I do not write it by hand. | High | Open |
| FR-003 | Override map in the run context | As a plan runner, I want `RunContext` to carry an optional `args_overrides` map from argument name to `Expr` so that any argument can be replaced. | High | Open |
| FR-004 | Schema shows overrides | As an MCP client, I want the tool schema to describe `run_cxt.args_overrides` as "argument name to Expr; replaces that argument", with `run_cxt` last. | High | Open |
| FR-005 | Overrides are ignored for now | As a plan runner, I want a step that receives `args_overrides` to ignore it until the middleware exists, so steps keep working with plain arguments. | High | Open |
| FR-010 | More Expr kinds | As a plan author, I want the `kind` of an `Expr` to include `bool` and `json` besides `element`, `window` and `string`, so any argument type can be replaced. | High | Open |
| FR-006 | Expr member validation | As a caller, I want an override whose Expr has a missing or extra member rejected as an invalid argument. Checking override keys is the middleware's work, not this mission's. | Medium | Open |
| FR-007 | Target is a string | As a caller, I want an element target to be a plain string, replaceable like any other argument. | Medium | Open |
| FR-008 | Existing steps converted | As a maintainer, I want all existing a11y step inputs and their tests moved to the new tags with no hand-written `run_cxt`. | High | Open |
| FR-009 | Docs match behaviour | As a reader, I want the generated step docs and `docs/drivers/step-macros.md` to explain how `scheme` and `kind` work, that `cel` computes a value and the id and selector schemes look an element up, and how overrides replace arguments. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | No regression | All existing tests of `hf-core`, `hf-driver-macros`, `hf-driver` and `hf-driver-a11y` pass after the change, with only the test edits that FR-008 requires. | Reliability | High | Open |
| NFR-002 | Clear errors | A tag error (for example a declared `run_cxt`) names the struct and the field in the compiler message in 100% of the cases covered by tests. | Usability | Medium | Open |
| NFR-003 | Schema stability | The tool schema of every step lists `run_cxt` as its last property in 100% of steps, checked by a test. | Reliability | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | No resolver here | This mission does not evaluate an Expr, check override keys, or build the middleware. That is a later mission. | Scope | High | Open |
| C-002 | One Expr type | The type stays `Expr`. There is no `PlanExpr`, no marker, and no `OrExpr` in step inputs. | Technical | High | Open |
| C-003 | Other tickets | Beads hf-kkz.7, .8, .11, .12, hf-vfj.8 and hf-vfj.9 do not use `OrExpr` directly. | Scope | High | Open |
| C-004 | Branch | The work lands on `feat/step-args-or-expr` and the owner merges it locally. | Process | Medium | Open |

### Key Entities

- **Step input**: the struct of a step's arguments, plus `run_cxt` last.
- **Expr**: `{scheme, kind, body}`, all three given. `kind` is one of `element`, `window`, `string`, `bool`, `json`.
- **RunContext**: where in a plan the step runs, plus the optional argument overrides.
- **Argument override**: argument name to `Expr`.
- **Target**: the string that names the element a step acts on.

## Assumptions

- Ignoring the override map until the middleware exists is the owner's choice. The step runs with the arguments as sent, so a caller must not rely on an override yet.
- A target string is an xa11y selector (a stable id is one: `[stable_id=".."]`). The step passes it to xa11y, which finds the element; no lookup is built here. Every step argument is plain JSON, so an element handle can never be an argument.
- The kinds `bool` and `json` are added here; `json` covers numbers, arrays and objects, such as a count or a list. The evaluator that produces them is a later mission.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of existing step inputs have no hand-written `run_cxt`.
- **SC-002**: 100% of step tool schemas show `run_cxt.args_overrides` and list `run_cxt` last.
- **SC-003**: A call with `args_overrides` runs the step with the arguments as sent, in 100% of the steps tested.
- **SC-004**: Zero `OrExpr` or `PlanExpr` mentions in step inputs and step bodies.
