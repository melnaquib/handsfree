# Mission Specification: Plan definition data types

**Mission Branch**: `feat/plan-def`  
**Created**: 2026-12-06  
**Status**: Draft  
**Input**: User description: "Define JSON-serializable plan definition data types in crate hf-driver: PlanDef, StepSpec, block nodes (step, sequence, loop, branch) and positional step ids, with serde and schemars. Not loadable into a Plan. Bead hf-coy.7."

## Domain Language

- **Plan definition** (`PlanDef`): the stored, JSON form of a plan: `id`, `rev`, `name`, `descr` and a list of nodes. It is data only.
- **Node**: one entry of a body: a plain step, a sequence, a loop or a branch. Blocks hold nodes of their own.
- **Step spec** (`StepSpec`): the settings of one plain step: texts, conditions, the tool it names (`method`, `args`; reference only), policy (`approval`, `danger`), failure handling and `args_overrides`.
- **Step id** (`StepId`): a system-assigned positional outline id such as `3.2.1`. The first number is the 1-based place in the plan's list, each further number the place among the children of the node before it. Depth is the number of segments. The plan id is not part of it. A pass suffix `3#2.1` means the first child of the second pass of block 3 (a loop body run again).
- **Tighten / raise**: a plan may only make approval stricter (`inherit` to `ask`) and only raise danger; it never lowers either.
- **Avoid**: user-named aliases for steps; "loadable" (these types are not loaded into a `Plan`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A plan is a JSON document (Priority: P1)

A plan author (or an agent) writes a plan as JSON: steps, a sequence, a loop, a branch on a CEL condition. The text parses into `PlanDef` and serializes back to the same document.

**Independent Test**: a JSON document with all four node kinds round-trips through `serde_json` unchanged.

**Acceptance Scenarios**:

1. **Given** a JSON plan with a step, a sequence, a loop and a branch, **When** it is parsed and serialized, **Then** the value equals the original.
2. **Given** a step with only `title`, **Then** all other members take their defaults (`approval` inherit, `danger` safe, `warn_on_fail` false, empty lists).
3. **Given** an unknown member or an unknown `kind`, **Then** parsing fails.

### User Story 2 - A schema describes the format (Priority: P1)

A tool can ask for the JSON Schema of `PlanDef` and show or validate plans with it. The schema says a step id is a string with a pattern.

**Acceptance Scenarios**:

1. **Given** `schemars::schema_for!(PlanDef)`, **Then** it is generated and contains the step id pattern.

### User Story 3 - Every node has a positional id (Priority: P1)

Given a `PlanDef`, a function walks the tree in order and gives every node its outline id; ids parse and print identically.

**Acceptance Scenarios**:

1. **Given** a plan with nested blocks, **When** ids are assigned, **Then** the pairs come in document order with ids like `1`, `2`, `2.1`, `2.2`, `3`.
2. **Given** `3.2`, **Then** `child(1)` is `3.2.1`, `with_pass(2)` on `3` is `3#2`, `parent()` of `3.2.1` is `3.2` and its depth is 3.
3. **Given** `""`, `0`, `1.0`, `01`, `1..2`, `1.`, `#2`, `1#0`, `1#02`, `a`, **Then** parsing fails with a clear error.

### Edge Cases

- `rev` is a number; a negative or fractional `rev` is rejected by serde.
- A loop with no children, a branch with an empty `else`: valid, ids simply have no children.
- A pass suffix only appears on a block's own segment; a pass of 0 or with leading zero is rejected.
- The pass suffix is never assigned by the walk (a pass exists only at run time); `with_pass` builds it for later use.
- `next` and `on_fail` hold step ids; whether they point at a real node is not checked here (loading comes later).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A new module `plan_def` in `hf-driver` defines `PlanDef { id, rev, name, descr, steps }`, a `Node` enum (`step`, `sequence`, `loop`, `branch`, tagged by `kind`), the block structs and `StepSpec`. All derive `Serialize`, `Deserialize` and `JsonSchema`, and reject unknown members.
- **FR-002**: `StepSpec` has `title`, `descr`, `notes`, `pre_conds`, `post_conds` (lists of `hf_core::Expr`, CEL bool), `method` and `args` (the tool name and a JSON object; reference only), `approval` (`inherit` or `ask`), `danger` (`safe`, `caution`, `dangerous`, `critical`, ordered), `warn_on_fail`, `timeout_ms`, `args_overrides` (name to `Expr`), `next` and `on_fail` (a `StepId`). There are no user-named aliases.
- **FR-003**: A loop has a body and an optional CEL bool `cond` (go on while true) and `max_passes`; a branch has a CEL bool `cond`, a `then` list and an `else` list; a sequence has a list of nodes.
- **FR-004**: `StepId` parses, prints and converts with `FromStr` and `Display`; serde writes it as a string; its JSON Schema is a string with the pattern of the outline form; it has `child(n)`, `with_pass(n)`, `depth()`, `parent()` and `segments()`.
- **FR-005**: Malformed ids are rejected with a clear `StepIdError`: empty, empty segment, zero number, leading zero, non-digit, a bad pass, a number too large.
- **FR-006**: `assign_ids(&PlanDef)` returns `Vec<(StepId, &Node)>` in document order, blocks before their children; a branch numbers its `then` nodes and then its `else` nodes as one run of children.
- **FR-007**: `hf_core::Expr` gains `Serialize` (it had only `Deserialize`), so it can be written back.
- **FR-008**: No conversion into a `Plan`, no `from_def`; `Plan`, `Run`, `SequencePlan` and the plan, run and plan_and_run MCP tools are not touched.
- **FR-009**: `docs/drivers/plan-def.md` describes the types, states they are not loadable yet, and is linked from `docs/drivers/README.md`. The bead hf-coy.7 notes are updated.

### Non-Functional Requirements

- **NFR-001**: `cargo fmt --check`, `cargo clippy -p hf-driver -p hf-core --all-targets -- -D warnings` and `cargo test -p hf-driver -p hf-core` pass, without a display.
- **NFR-002**: Each requirement has a test in `plan_def_tests.rs`.
- **NFR-003**: Docs state what is true now; the reference project is not mentioned.
- **NFR-004**: One new dependency edge only: `schemars` (already a workspace dependency) for `hf-driver`.

## Success Criteria

- A JSON plan with all four node kinds round-trips and has a schema with the id pattern.
- Ids of a nested plan are assigned in outline order and survive print and parse.
- Nothing in the existing plan code changed.

## Assumptions

- `Expr` stays a `{scheme, kind, body}` object; conditions are `Expr`s of kind `bool`, scheme `cel`, and this mission does not check scheme or kind (loading will).
- Decisions taken without asking are in the decision ledger of this mission.
