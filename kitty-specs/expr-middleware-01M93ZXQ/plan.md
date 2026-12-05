# Implementation Plan: Expr evaluator and args_overrides middleware

**Branch**: `feat/expr-middleware` | **Date**: 2026-12-05 (rewritten after the design was built) | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/expr-middleware-01M93ZXQ/spec.md`

## Summary

The coordination skeleton is built (first slice, commits `dce0dde`, `75bedfd`, `2db006c`): one `CoordMiddleware` per server holds the `DriverHooks` of every driver, finds the driver by `run_cxt.driver_id`, reports progress, awaits `step_turn`, then replaces the args with what the driver's `eval_overrides` returns. What remains is on the driver side: the xa11y driver's real `eval_overrides` reads `run_cxt.args_overrides`, evaluates each `Expr` by its scheme, validates keys and kinds, and replaces the arguments all or none; the two xa11y schemes (`xa11y_selector`, `xa11y_stable_id`, kind `element`) produce selector strings; the docs are updated. There is no evaluator registry and no per-scheme trait.

## Technical Context

**Language/Version**: Rust 1.100, edition 2021 (workspace `Cargo.toml`)
**Primary Dependencies**: `pmcp` 2.23, `serde_json`, `hf-core`, `hf-driver` (all already in `hf-driver-a11y`); `xa11y` =0.16.1 (already there). No new dependency.
**Storage**: N/A
**Testing**: `cargo test` per crate; unit tests in `*_tests.rs`; calls through a real pmcp server on an in-memory transport as in `crates/hf-driver-a11y/tests/coord_hooks.rs`; tests first (directive 034).
**Target Platform**: Linux first.
**Project Type**: single Rust workspace (`crates/`)
**Performance Goals**: N/A. Every coordinated call pays the 5 s `step_turn` stub until the owner replaces it.
**Constraints**: step inputs stay plain; no `OrExpr`/`PlanExpr`; `Expr.kind` a `String`; fail closed and all or none; no new dependency; no `unwrap`/`expect` outside tests.
**Scale/Scope**: 2 to 3 new files in `hf-driver-a11y`, possibly one helper in `hf-driver` (open question), docs.

## Charter Check

- **Single sources of truth (024, 032):** argument names come from the tool schema, not a second list; the kind rules live in one function; the schemes live in one dispatch in the driver. Pass.
- **Test-first (034), tests as scaffold (041):** each concern starts with a failing test. Pass.
- **Safety, an unapproved action is the costliest failure:** an override that cannot be applied rejects the call before the step; nothing is skipped silently; all or none; evaluations produce values and never act. Pass.
- **Living documentation (037):** `docs/drivers/step-macros.md` changes with the code; ADR 0007 and `architecture.md` were updated by the first slice. Pass.
- **Supply chain (051):** no dependency change; `cel` comes later. Pass.

Post-design re-check: unchanged.

## Project Structure

### Documentation (this mission)

```
kitty-specs/expr-middleware-01M93ZXQ/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/
│   ├── eval-overrides.md
│   └── driver-hooks.md
└── tasks.md
```

### Source Code (repository root)

```
crates/hf-driver/src/                 # BUILT: coord_middleware.rs, lib.rs, registry.rs
crates/hf-driver-a11y/src/
├── overrides.rs        # NEW: parse args_overrides, dispatch by scheme, all or none, errors
├── xa11y_exprs.rs      # NEW: xa11y_selector, xa11y_stable_id
└── driver.rs           # eval_overrides calls overrides.rs (coord_hooks already built)
crates/hf-driver-a11y/tests/           # overrides through a real server
crates/hf-driver/src/                  # maybe: a shared validation helper (open question)
docs/drivers/step-macros.md
```

**Structure Decision**: the driver owns evaluation; `hf-driver` stays generic. Whether key and kind validation is a shared helper in `hf-driver` or a middleware feature is the open question (research R4).

## Complexity Tracking

No Charter Check violations.

## Implementation Concern Map

> Concerns are not work packages; `/spec-kitty.tasks` decides the slicing.

### IC-00 — Coordination skeleton (DONE)

- **Purpose**: `CoordMiddleware`, `DriverHooks`, `Driver::{id, descr, report_progress, eval_overrides, coord_hooks}`, multi-driver lookup by `run_cxt.driver_id`, uncoordinated calls untouched, docs of ADR 0007 and `architecture.md`.
- **Relevant requirements**: FR-001 to FR-005
- **Evidence**: commits `dce0dde`, `75bedfd`, `2db006c`; tests `coord_middleware_tests.rs`, `tests/coord_hooks.rs`.

### IC-01 — Override evaluation in the xa11y driver

- **Purpose**: `eval_overrides` reads `run_cxt.args_overrides` (map argument name to `Expr`), evaluates each `Expr` by scheme, checks the value against the kind, replaces the arguments all or none, and fails with an error that names argument, scheme and kind.
- **Relevant requirements**: FR-006, FR-008, FR-009
- **Affected surfaces**: `hf-driver-a11y/src/overrides.rs`, `driver.rs`
- **Sequencing/depends-on**: none
- **Risks**: how `StepError` carries a message that names argument, scheme and kind (check `crates/hf-driver/src/error.rs`); how the error reaches the client.

### IC-02 — Key validation (open question)

- **Purpose**: a key must be an argument of the step and not `run_cxt`; the valid arguments are listed in the error.
- **Relevant requirements**: FR-007
- **Affected surfaces**: option A: a shared function in `hf-driver` that drivers call from `eval_overrides` with the tool's argument names; option B: a driver-level `eval_expr` hook, with the generic mechanics in `CoordMiddleware`. Either way the names come from the tool's input schema.
- **Sequencing/depends-on**: IC-01; the owner's choice.
- **Risks**: `eval_overrides` gets only `args` and `run_cxt`, not the tool name; the tool name or its argument names must reach the hook (option A: a parameter or a closure; option B: the middleware has `tool_name`).

### IC-03 — The xa11y schemes

- **Purpose**: `xa11y_selector` (parsed with xa11y's selector parser, returned as is) and `xa11y_stable_id` (`[stable_id="<escaped body>"]`), kind `element` only.
- **Relevant requirements**: FR-010, FR-011
- **Affected surfaces**: `hf-driver-a11y/src/xa11y_exprs.rs`, one line in the dispatch of `overrides.rs`
- **Sequencing/depends-on**: IC-01 (dispatch)
- **Risks**: escaping rules of xa11y string literals (`xa11y-core` `selector.rs`); the open question for `window` and `desktop`.

### IC-04 — Docs

- **Purpose**: `docs/drivers/step-macros.md` says overrides are applied by the driver's `eval_overrides`, lists the schemes that exist and those that do not.
- **Relevant requirements**: FR-012
- **Sequencing/depends-on**: IC-01 to IC-03
- **Risks**: docs must not promise `cel`.

### Follow-ups (not planned)

`cel` (variables undefined in ADR 0002), `xa11y_app`, `xa11y_pid`, kinds `window`/`desktop`, batch steps `nodes_trees` and `nodes_infos`, replacing the 5 s `step_turn` stub and the `report_progress` stub, removing the unused `hf_core::OrExpr`.

## Open Items

Three deferred decisions, markers in the spec: who validates keys and kinds and where the argument names come from; the selector for `window` and `desktop`; the variables of `cel`. Only the first affects planned work (IC-02).
