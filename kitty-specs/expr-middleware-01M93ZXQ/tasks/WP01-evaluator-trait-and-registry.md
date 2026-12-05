---
work_package_id: WP01
title: Evaluator trait and registry
dependencies: []
requirement_refs:
- FR-001
- FR-002
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T001
- T002
- T003
- T004
- T005
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver/src/
create_intent:
- crates/hf-driver/src/expr_eval.rs
- crates/hf-driver/src/expr_eval_tests.rs
execution_mode: code_change
owned_files:
- crates/hf-driver/src/expr_eval.rs
- crates/hf-driver/src/expr_eval_tests.rs
- crates/hf-driver/src/lib.rs
- crates/hf-driver/src/registry.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 – Evaluator trait and registry

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/expr-middleware`
- **Merge target branch**: `feat/expr-middleware`

## Project rules that apply to every subtask

- Test first: write each failing test before the code it covers (directive 034).
- No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr`, `PlanExpr` or marker; step inputs stay plain JSON types.
- Owner decisions (see `decisions/` of the mission): one evaluator per scheme; `cel`, `xa11y_app`, `xa11y_pid` and batch steps are NOT in this mission.
- Read first: `kitty-specs/expr-middleware-01M93ZXQ/spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/`, `crates/hf-driver/src/coord_middleware.rs`, `docs/drivers/step-macros.md`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and the tests of the crates you change must pass. Do not edit files outside `owned_files` except a one-line change with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

`hf-driver` has `ExprEvaluator`, `EvalError` and `ExprRegistry`; `Driver::expr_registry()` defaults to an empty registry. Done when `cargo test -p hf-driver` and clippy `-D warnings` pass.

## Subtasks

### T001
Write failing tests in `expr_eval_tests.rs` with a fake evaluator: register and get by scheme; registering a scheme twice fails with an error naming the scheme; `get` of an unknown scheme is `None`; `merge` of two registries combines them and fails on a shared scheme; the evaluator is called through `Arc<dyn ExprEvaluator>` and returns its value.

### T002
Implement in `expr_eval.rs`: `#[async_trait] pub trait ExprEvaluator: Send + Sync { async fn evaluate(&self, expr: &Expr) -> Result<Value, EvalError>; }` and `EvalError` (`thiserror`): `UnknownScheme(String)`, `UnsupportedKind { scheme, kind }`, `Failed { scheme, message }`.

### T003
Implement `ExprRegistry` (`Default`, `Clone`, `Debug`): `register(scheme, Arc<dyn ExprEvaluator>) -> Result<(), RegistryError>`, `get(&str) -> Option<&Arc<dyn ExprEvaluator>>`, `merge(self, other) -> Result<Self, RegistryError>`, `schemes()` in sorted order (use a `BTreeMap`).

### T004
Add `Driver::expr_registry(&self) -> ExprRegistry` with an empty default, and `ErasedDriver::expr_registry` implemented for every driver in `registry.rs`. Test that a driver without an override gives an empty registry.

### T005
Export `ExprEvaluator`, `EvalError`, `ExprRegistry`, `RegistryError` from `lib.rs`; update the crate docs paragraph that lists what the crate holds.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of `hf-driver` pass; `hf-driver-a11y` still builds.

## Risks

The trait must be object safe: use `async_trait`, not `async fn` in a plain trait.

## Reviewer guidance

Check FR-001 and FR-002 are each covered by a test, the registry refuses duplicates, and nothing outside the owned files changed.

## Activity Log

