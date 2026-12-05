# Research: Step arguments accept a value or an Expr

## R1 — How can a macro add a field to the input struct?

- **Decision**: `step_input` is an attribute macro on the struct. It appends one named field and returns the struct.
- **Rationale**: the tags `step_read_input` and `step_act_input` already sit on every input struct (15 today) and are no-ops (`step_io.rs`). An attribute macro sees the struct together with the derives written after it, and the derives then read the new field, so `Deserialize` and `JsonSchema` include it. The tag must be written above the derives; the tests check that order.
- **Alternatives considered**: (a) `step_coord` on the function: it never sees the struct. (b) A derive macro: a derive cannot add a field. (c) Keep the hand-written field: rejected by the owner.

## R2 — Which path does the generated field use?

- **Decision**: `::hf_core::RunContext`.
- **Rationale**: `hf-driver-a11y` already depends on `hf-core` (its steps import `hf_core::RunContext`). The macro crate takes no runtime dependency on `hf-core` (it is a dev-dependency only), so a new driver crate that uses the tag must depend on `hf-core`; the error message when it does not is the compiler's own, and the quickstart notes it.
- **Alternatives considered**: re-export through `hf-driver` (adds a path to learn, no benefit now).

## R3 — What type holds the overrides?

- **Decision**: `Option<BTreeMap<String, Expr>>` in `RunContext`, `#[serde(default)]`.
- **Rationale**: ordered keys make schemas, errors and test output deterministic; absent and empty mean the same; `RunContext` has no `deny_unknown_fields`, so older callers keep working. `Expr` keeps `deny_unknown_fields`, so a missing or extra member is rejected by deserialization (FR-006, the member part).
- **Alternatives considered**: `HashMap` (unstable order); a list of pairs (a duplicate key becomes possible).

## R4 — Is `Expr.kind` an enum?

- **Decision**: no. It stays a `String`; the allowed values (`element`, `window`, `string`, `bool`, `json`) are documented on the type and in the generated step docs. (Owner decision, recorded in the ledger.)
- **Rationale**: new kinds then need no code change; the evaluator mission decides which kinds a scheme accepts.
- **Alternatives considered**: an enum `ExprKind` (closed schema, rejected by the owner).

## R5 — What does a step do with overrides now?

- **Decision**: nothing. No code reads `args_overrides`; the step runs with the arguments as sent.
- **Rationale**: owner decision. A test pins the behaviour so the later middleware changes it on purpose.
- **Risk**: a plan author may think an override applied. The docs and the schema description say that overrides are ignored until the middleware exists.

## R6 — What is `Target` on the wire?

- **Decision**: a plain string. In code, `Target` is `Element(Box<Element>)` (in-process) or `Id(String)` (from the wire). `element()` returns `Unsupported` for `Id`: nothing resolves an id to an element yet.
- **Rationale**: the owner wants the target to be a string, not an `Expr`. Resolution is the same gap the `Expr` variant has today.
- **Alternatives considered**: `Target` as a newtype over `String` only (loses the in-process `Element` used by tests).

## R7 — Key validation

- **Decision**: not in this mission. Checking that an override key names an argument (and is not `run_cxt`) is middleware work (owner decision). Member validation of each `Expr` comes from deserialization now.
- **Rationale**: only the code that applies overrides needs the check, and it can read the argument names from the step's tool schema.
