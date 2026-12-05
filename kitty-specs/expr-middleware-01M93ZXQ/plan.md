# Implementation Plan: Expr evaluator and args_overrides middleware

**Branch**: `feat/expr-middleware` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/expr-middleware-01M93ZXQ/spec.md`

## Summary

A new pmcp tool middleware reads `run_cxt.args_overrides` from a call's JSON, checks each key against the step's input schema, evaluates each `Expr` with the evaluator registered for its scheme, checks the value against the kind, and replaces the arguments, all or none, before the step reads its input. The evaluator trait and registry are platform neutral and live in `hf-driver`; the two xa11y evaluators (`xa11y_selector`, `xa11y_stable_id`, kind `element`) live in `hf-driver-a11y`. `cel`, `xa11y_app`, `xa11y_pid`, the kinds `window` and `desktop` and the batch steps are follow-ups.

## Technical Context

**Language/Version**: Rust 1.100, edition 2021 (workspace `Cargo.toml`)
**Primary Dependencies**: `pmcp` 2.23 (`ToolMiddleware`), `async-trait`, `serde_json`, `thiserror`, `hf-core` (all already in `hf-driver`); `xa11y` =0.16.1 (already in `hf-driver-a11y`). No new dependency.
**Storage**: N/A
**Testing**: `cargo test` per crate; unit tests in `*_tests.rs` next to the code with fake evaluators; calls through a real pmcp server on an in-memory transport, as `crates/hf-driver-a11y/tests/middleware_via_server.rs` does; tests first (directive 034).
**Target Platform**: Linux first; the core is platform neutral.
**Project Type**: single Rust workspace (`crates/`)
**Performance Goals**: N/A (one map lookup and a few evaluations per call)
**Constraints**: step inputs stay plain; no `OrExpr`/`PlanExpr`; fail closed and all or none; no new dependency; no `unwrap`/`expect` outside tests.
**Scale/Scope**: about 4 new files in `hf-driver`, 1 in `hf-driver-a11y`, one hook in `hf-handeye-core`, docs.

## Charter Check

- **Single sources of truth (024, 032):** argument names come from the tool schema, not a second list; the `kind` rules live in one function in the middleware; the schemes live in the registry only. Pass.
- **Test-first (034), tests as scaffold (041):** each concern starts with a failing test with a fake evaluator. Pass.
- **Safety, an unapproved action is the costliest failure:** an override that cannot be applied rejects the call; nothing is skipped silently; the call is all or none; evaluators produce values and never act. Pass. Residual risk: an evaluator is trusted code; the xa11y ones are pure.
- **Living documentation (037):** `docs/drivers/step-macros.md` and `STEP_DOC` change with the code. Pass.
- **Supply chain (051):** no dependency change; `cel` (0.15.0, ADR 0002) comes with its own mission. Pass.

Post-design re-check: unchanged.

## Project Structure

### Documentation (this mission)

```
kitty-specs/expr-middleware-01M93ZXQ/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/
│   ├── expr-evaluator.md
│   └── args-overrides-middleware.md
└── tasks.md             # by /spec-kitty.tasks
```

### Source Code (repository root)

```
crates/hf-driver/src/
├── expr_eval.rs                        # NEW: ExprEvaluator, EvalError, ExprRegistry
├── expr_eval_tests.rs                  # NEW
├── args_overrides_middleware.rs        # NEW: ArgsOverridesMiddleware, ArgNames
├── args_overrides_middleware_tests.rs  # NEW
├── lib.rs                              # exports, Driver::expr_registry (default empty)
└── registry.rs                         # ErasedDriver::expr_registry
crates/hf-driver-a11y/src/
├── expr_eval.rs                        # NEW: Xa11ySelectorEval, Xa11yStableIdEval
└── driver.rs                           # supplies the registry
crates/hf-driver-a11y/tests/            # overrides via a real server
crates/hf-handeye-core/src/lib.rs       # installs the middleware after the coordination one
docs/drivers/step-macros.md
```

**Structure Decision**: extend `hf-driver` (trait, registry, middleware) and `hf-driver-a11y` (evaluators); no new crate. `hf-handeye-core` only wires.

## Complexity Tracking

No Charter Check violations.

## Implementation Concern Map

> Concerns are not work packages; `/spec-kitty.tasks` decides the slicing.

### IC-01 — Evaluator trait and registry

- **Purpose**: `ExprEvaluator` (async, `Expr` to JSON value, `EvalError`), `ExprRegistry` (scheme to evaluator, duplicates refused, lookup error names the scheme).
- **Relevant requirements**: FR-001, FR-002, C-004, NFR-003
- **Affected surfaces**: `crates/hf-driver/src/expr_eval.rs`, `lib.rs`
- **Sequencing/depends-on**: none
- **Risks**: the trait must stay object safe (`Arc<dyn ExprEvaluator>`), hence `async_trait`.

### IC-02 — The override middleware

- **Purpose**: parse `run_cxt.args_overrides`, validate keys against `ArgNames`, evaluate in key order, check kinds, apply all or none, leave `run_cxt` as it is.
- **Relevant requirements**: FR-003, FR-005, FR-006, FR-007, FR-008, FR-009, NFR-002, NFR-004
- **Affected surfaces**: `args_overrides_middleware.rs` and its tests
- **Sequencing/depends-on**: IC-01; prerequisite mission (`RunContext.args_overrides`)
- **Risks**: pmcp's invalid-params error constructor and how a middleware error reaches the client; checked first with a test through a real server.

### IC-03 — Installation and ordering

- **Purpose**: `Driver::expr_registry()` (default: empty), `ErasedDriver::expr_registry()`, `build_handeye_server` adds the middleware with a priority above `CoordMiddleware`'s 50 and fills `ArgNames` from the registered tools' input schemas.
- **Relevant requirements**: FR-004, FR-012 (wiring), NFR-002
- **Affected surfaces**: `lib.rs`, `registry.rs`, `hf-handeye-core/src/lib.rs`
- **Sequencing/depends-on**: IC-02
- **Risks**: a `ToolMiddleware` can only be added before `build()`, but tool schemas exist only after `register()`: `ArgNames` is a shared cell the installer fills after `build()` (research R4); a call with overrides before it is filled is rejected, not passed on.

### IC-04 — The xa11y evaluators

- **Purpose**: `xa11y_selector` (body parsed as an xa11y selector, produced as is) and `xa11y_stable_id` (`[stable_id="<escaped body>"]`), kind `element` only; the a11y driver supplies them in its registry.
- **Relevant requirements**: FR-010, FR-011, FR-012
- **Affected surfaces**: `crates/hf-driver-a11y/src/expr_eval.rs`, `driver.rs`
- **Sequencing/depends-on**: IC-01 (registry), IC-03 for the server test
- **Risks**: the escaping rules of xa11y string literals (check `selector.rs`); the open question for `window`/`desktop` kinds.

### IC-05 — Docs

- **Purpose**: the docs say overrides are applied, list the schemes that exist and the ones that do not.
- **Relevant requirements**: FR-013
- **Affected surfaces**: `docs/drivers/step-macros.md`, `STEP_DOC` if it still says overrides are ignored
- **Sequencing/depends-on**: IC-03, IC-04
- **Risks**: docs must not promise `cel`.

## Open Items

Two deferred decisions, shown as markers in the spec: the selector for kinds `window` and `desktop`; the variables of `cel`. Neither blocks IC-01 to IC-03 or the `element` kind.
