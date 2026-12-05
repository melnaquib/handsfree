# Mission Specification: Step arguments accept a value or an Expr

**Mission Branch**: `feat/step-args-or-expr`  
**Created**: 2026-12-05  
**Status**: Draft  
**Input**: User description: "Step arguments accept either a value or an Expr (OrExpr) in step method signatures. Bead hf-coy.4."

## Domain Language

- **Step**: a driver method tagged `step_read` or `step_act`. It takes one `<Step>StepInput` struct and returns a `<Step>StepOutput`.
- **Argument**: a field of a step's input struct, except `run_cxt`.
- **Expr**: a reference `{scheme, kind, body}` that something other than the step resolves to a value.
- **OrExpr**: an argument given either as its plain value or as an Expr.
- **Avoid**: "parameter" and "arg" as synonyms for argument; "expression" for Expr.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Give any step argument as a value or an Expr (Priority: P1)

A plan author or MCP caller calls a driver step. For every argument of the step they may give either the plain value (`3`) or an Expr. The tool's published schema says so for each argument, and the generated step docs are true.

**Why this priority**: the step docs already promise "All Function arguments are Replaceable with Expr", but only the element target accepts an Expr today.

**Independent Test**: read a step's tool schema and call the step with a plain value for every argument; then call it with an Expr for one argument.

**Acceptance Scenarios**:

1. **Given** a step with a `depth` argument, **When** the caller sends `3`, **Then** the step runs with `depth` equal to 3.
2. **Given** the same step, **When** the caller sends `{scheme, kind, body}` for `depth`, **Then** the step returns an `Unsupported` error and the step body does not run.
3. **Given** any step, **When** its tool schema is read, **Then** every argument other than `run_cxt` accepts both a plain value and an Expr.

---

### User Story 2 - Step authors write only the real arguments (Priority: P1)

A step author declares an input struct with plain argument types and the `step_read_input` or `step_act_input` tag. They do not write `run_cxt`, and they do not write `OrExpr`.

**Why this priority**: it keeps step bodies and tests simple, and it keeps the rule "every argument is replaceable" in one place.

**Independent Test**: declare a step input with plain fields and check the tool schema and the step body's view.

**Acceptance Scenarios**:

1. **Given** an input struct with plain fields, **When** it is tagged, **Then** the tool schema lists the fields followed by `run_cxt` as the last property.
2. **Given** a field of type `Option<T>`, **When** it is tagged, **Then** the argument stays optional and an absent argument stays absent.
3. **Given** the step body, **When** it runs, **Then** it receives only plain values and never an Expr.

---

### User Story 3 - An element target is a plain string (Priority: P2)

The element argument of a step (`Target`) is a plain string, as every other argument is, and can also be replaced by an Expr.

**Why this priority**: `Target` is the one argument that today is an Expr only; it must follow the same rule as all others.

**Independent Test**: call a step with a string target, then with an Expr target.

**Acceptance Scenarios**:

1. **Given** a step that acts on an element, **When** the caller sends the target as a string, **Then** the step accepts it.
2. **Given** the same step, **When** the caller sends an Expr as the target, **Then** the step returns `Unsupported` without running the body.

---

### Edge Cases

- A caller sends an Expr with a missing member (`scheme`, `kind` or `body`): the call is rejected as an invalid argument, not as `Unsupported`.
- A caller sends a value of the wrong type for a field: rejected as an invalid argument.
- A step has several Expr arguments: the step returns `Unsupported` once and does not run the body.
- A step input has no arguments except `run_cxt`: it still gets `run_cxt` last.
- `run_cxt` is sent as an Expr: rejected, it is never an Expr.
- Input struct already declares `run_cxt`: the tag reports a clear compile error instead of adding a second one.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | One shared input macro | As a driver author, I want `step_read_input` and `step_act_input` to both call one new macro `step_input` so that the input rules exist in one place. | High | Open |
| FR-002 | run_cxt added automatically | As a step author, I want `run_cxt: Option<RunContext>` added as the last field of every tagged input so that I do not write it by hand. | High | Open |
| FR-003 | Arguments wrapped | As a caller, I want every argument other than `run_cxt` to accept a value or an Expr so that the step docs are true. | High | Open |
| FR-004 | Optional arguments stay optional | As a caller, I want `Option<T>` arguments to stay optional and absent when I omit them. | High | Open |
| FR-005 | Step body sees plain values | As a step author, I want the macros to unwrap the arguments before the body runs so that my body and tests keep plain types. | High | Open |
| FR-006 | Expr gives Unsupported | As a caller, I want a step that receives an Expr to return `Unsupported` before its body runs, until a middleware resolves Exprs. | High | Open |
| FR-007 | Schema shows both forms | As an MCP client, I want each argument's schema to accept both the plain value and an Expr, with `run_cxt` last. | High | Open |
| FR-008 | Target is a string | As a caller, I want an element target to be a plain string, replaceable by an Expr like any other argument. | Medium | Open |
| FR-009 | Existing steps converted | As a maintainer, I want all existing a11y step inputs and their tests moved to the new tags with no hand-written `run_cxt`. | High | Open |
| FR-010 | Docs match behaviour | As a reader, I want the generated step docs and `docs/drivers/step-macros.md` to describe the new behaviour. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | No regression | All existing tests of `hf-core`, `hf-driver-macros`, `hf-driver` and `hf-driver-a11y` pass after the change, with only the test edits that FR-009 requires. | Reliability | High | Open |
| NFR-002 | Clear errors | A tag error (for example a declared `run_cxt`) names the struct and the field in the compiler message in 100% of the cases covered by tests. | Usability | Medium | Open |
| NFR-003 | Schema stability | The tool schema of every step lists `run_cxt` as its last property in 100% of steps, checked by a test. | Reliability | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | No resolver here | This mission does not resolve an Expr to a value. A middleware does that in a later mission. | Scope | High | Open |
| C-002 | Macro-only conversion | Step authors do not write `OrExpr` in step code; only the input macros do. | Technical | High | Open |
| C-003 | Other tickets | Beads hf-kkz.7, .8, .11, .12 and hf-vfj.8 do not use `OrExpr` directly. | Scope | High | Open |
| C-004 | Branch | The work lands on `feat/step-args-or-expr` and the owner merges it locally. | Process | Medium | Open |

### Key Entities

- **Step input**: the struct of a step's arguments, plus `run_cxt` last.
- **Expr**: `{scheme, kind, body}`, all three given.
- **OrExpr**: an argument that is a value or an Expr.
- **Target**: the string that names the element a step acts on.
- **RunContext**: where in a plan the step runs; only set as part of a plan.

## Assumptions

- A target string names an element the way a stable id or a selector does. The exact grammar is a planning decision, not part of this mission's behaviour.
- `Unsupported` is the existing step error for a feature that is not built yet.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of existing step inputs have no hand-written `run_cxt` and no hand-written `OrExpr`.
- **SC-002**: 100% of step tool schemas accept a value or an Expr for every argument except `run_cxt`.
- **SC-003**: A call with an Expr for any argument returns `Unsupported` and runs no step body, in 100% of the steps tested.
- **SC-004**: Step body code needs no change to handle arguments: zero `OrExpr` mentions in step bodies.
