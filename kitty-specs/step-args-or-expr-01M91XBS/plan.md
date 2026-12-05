# Implementation Plan: Step arguments accept a value or an Expr

**Branch**: `feat/step-args-or-expr` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/step-args-or-expr-01M91XBS/spec.md`

## Summary

Step inputs stay plain. The run context gets an optional `args_overrides` map from argument name to `Expr`, which a later middleware evaluates and applies. A new `step_input` macro, called by `step_read_input` and `step_act_input`, adds `run_cxt` as the last field of every step input. The element `Target` becomes a plain string on the wire. The docs and the schema describe how `scheme`, `kind` and overrides work. Nothing evaluates an `Expr` in this mission, and steps ignore `args_overrides`.

## Technical Context

**Language/Version**: Rust 1.100, edition 2021 (workspace `Cargo.toml`)
**Primary Dependencies**: `darling`, `proc-macro2`, `quote`, `venial` (macros); `schemars`, `serde` (types); `pmcp` (tool schema). No new dependency.
**Storage**: N/A
**Testing**: `cargo test` per crate: unit tests next to the code (`*_tests.rs`), `hf-driver-a11y/tests/` for the schema and the step calls through a real pmcp server (`middleware_via_server.rs`); tests first (directive 034).
**Target Platform**: Linux (the a11y driver); the changed crates are platform-neutral.
**Project Type**: single Rust workspace (`crates/`)
**Performance Goals**: N/A (compile-time macro and a schema change)
**Constraints**: no `OrExpr` or `PlanExpr` in step inputs; no evaluator; `run_cxt` last in every schema; `Expr.kind` stays a `String` (decision recorded).
**Scale/Scope**: 15 tagged input structs in `hf-driver-a11y` (`steps_read.rs`, `steps_act.rs`), one macro file, two `hf-core` types, three doc places.

## Charter Check

Gates from the charter's directives, checked before research and after design:

- **Single sources of truth (024, 032):** the `run_cxt` rule lives only in `step_input`; the allowed `kind` values are written once, in the `Expr` doc, and `STEP_DOC` points to it. Pass.
- **Test-first (034), tests as scaffold (041):** each concern starts with a failing test; the schema test (`run_cxt` last) stays. Pass.
- **Safety: an unapproved action is the costliest failure:** ignoring `args_overrides` runs the step with the arguments as sent, which are the arguments the caller approved. An override is never applied unapproved because nothing applies it. Pass, and recorded as a risk below.
- **Living documentation (037):** `docs/drivers/step-macros.md`, `STEP_DOC` and the macro crate docs change with the code. Pass.
- **Bulk edit (035):** not a rename; the 15 inputs lose one line each. Pass.
- **Supply chain (051):** no dependency change. Pass.

Post-design re-check: unchanged.

## Project Structure

### Documentation (this mission)

```
kitty-specs/step-args-or-expr-01M91XBS/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── run-context.schema.md
│   └── step-input-macro.md
└── tasks.md             # created by /spec-kitty.tasks, not by this command
```

### Source Code (repository root)

```
crates/hf-core/src/
├── run_context.rs       # + args_overrides
├── expr.rs              # doc: scheme and kind values
└── run_context_tests.rs # new tests
crates/hf-driver-macros/src/
├── step_input.rs        # NEW: adds run_cxt, checks the struct
├── step_io.rs           # step_*_input call step_input; outputs unchanged
├── step_doc.rs          # STEP_DOC wording
└── step_input_tests.rs  # NEW
crates/hf-driver-a11y/src/
├── steps_read.rs, steps_act.rs  # remove hand-written run_cxt
└── target.rs            # Target: element or plain string
crates/hf-driver-a11y/tests/     # schema, overrides ignored
docs/drivers/step-macros.md
```

**Structure Decision**: extend the existing crates; no new crate. `hf-core` owns the data types, `hf-driver-macros` the macro, `hf-driver-a11y` the migration.

## Complexity Tracking

No Charter Check violations.

## Implementation Concern Map

> Concerns are not work packages; `/spec-kitty.tasks` decides the slicing.

### IC-01 — Override map in the run context

- **Purpose**: `RunContext` carries `args_overrides: Option<BTreeMap<String, Expr>>`, optional and ordered; `Expr` docs list `scheme` and `kind` values.
- **Relevant requirements**: FR-003, FR-009 (the `Expr` doc part)
- **Affected surfaces**: `crates/hf-core/src/run_context.rs`, `expr.rs`, their tests
- **Sequencing/depends-on**: none
- **Risks**: the schema of `RunContext` changes for every step; the `run_cxt` schema test must still pass.

### IC-02 — The `step_input` macro

- **Purpose**: add `run_cxt: Option<::hf_core::RunContext>` last, with a doc line; fail with a clear message if `run_cxt` already exists or the struct has no named fields; generate `ARG_NAMES` for the later middleware.
- **Relevant requirements**: FR-001, FR-002, FR-004, NFR-002, NFR-003
- **Affected surfaces**: `step_input.rs`, `step_io.rs`, `lib.rs`, `driver.rs` (no change expected)
- **Sequencing/depends-on**: IC-01 (the field type)
- **Risks**: an attribute macro runs before the `#[derive]`s that follow it, so the added field must be visible to `Deserialize` and `JsonSchema`; the tag must be written before the derives.

### IC-03 — Migrate the a11y steps and `Target`

- **Purpose**: remove the hand-written `run_cxt` from all 15 inputs; `Target` is a plain string on the wire (`Element` stays for in-process use).
- **Relevant requirements**: FR-007, FR-008, FR-005, NFR-001
- **Affected surfaces**: `steps_read.rs`, `steps_act.rs`, `target.rs`, `hf-driver-a11y/tests/*`
- **Sequencing/depends-on**: IC-02
- **Risks**: tests build inputs with `run_cxt: None`; they keep compiling because the field is added, not removed.

### IC-04 — Docs and schema text

- **Purpose**: `STEP_DOC` and `docs/drivers/step-macros.md` explain `scheme`, `kind` and overrides truthfully; the `run_cxt` schema description says "argument name to Expr; replaces that argument".
- **Relevant requirements**: FR-004, FR-009
- **Affected surfaces**: `step_doc.rs`, `docs/drivers/step-macros.md`, the macro crate docs
- **Sequencing/depends-on**: IC-01, IC-02
- **Risks**: the docs must say that overrides are ignored for now, so the promise stays honest.

## Open Items

- [NEEDS CLARIFICATION: FR-006 key validation (an override key that is not an argument, or is `run_cxt`) needs the middleware; this mission generates `ARG_NAMES`, the check lands with the middleware] <!-- decision_id: 01M93AK0FSCBQTQ9MGBAASZKKN -->
