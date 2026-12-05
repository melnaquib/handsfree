---
work_package_id: WP01
title: Run context overrides and Expr docs
dependencies: []
requirement_refs:
- FR-003
- FR-006
- FR-009
- FR-010
planning_base_branch: feat/step-args-or-expr
merge_target_branch: feat/step-args-or-expr
branch_strategy: Planning artifacts for this mission were generated on feat/step-args-or-expr. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/step-args-or-expr unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-step-args-or-expr-01M91XBS
base_commit: 2b46ab343d09b45566aba2fadb254979b2ff534f
created_at: '2026-12-05T20:47:42.731410+00:00'
subtasks:
- T001
- T002
- T003
- T004
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-core/
create_intent:
- crates/hf-core/src/run_context_tests.rs
execution_mode: code_change
owned_files:
- crates/hf-core/src/run_context.rs
- crates/hf-core/src/run_context_tests.rs
- crates/hf-core/src/expr.rs
- crates/hf-core/src/expr_tests.rs
- crates/hf-core/src/lib.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 – Run context overrides and Expr docs

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/step-args-or-expr`
- **Merge target branch**: `feat/step-args-or-expr`

## Project rules that apply to every subtask

- Test first: write each failing test before the code it covers (directive 034).
- No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr`, `PlanExpr`, marker or `Expr` inside step inputs; step inputs are plain JSON types.
- The owner decided: `Expr.kind` stays a `String`; steps ignore `args_overrides`; override key validation and Expr evaluation are middleware work and are NOT part of this mission.
- Read first: `kitty-specs/step-args-or-expr-01M91XBS/spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/`, and `docs/drivers/step-macros.md`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and the tests of the crates you change must pass. Do not edit files outside `owned_files` except a one-line change with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

Add the optional `args_overrides` map to `RunContext` and document `Expr`'s `scheme` and `kind` values. Done when: `cargo test -p hf-core` and `cargo clippy -p hf-core --all-targets -- -D warnings` pass; `args_overrides` is optional on the wire.

## Subtasks

### T001
Write failing tests in `run_context_tests.rs` (new file, add `#[cfg(test)] #[path = "run_context_tests.rs"] mod tests;` to `run_context.rs`): JSON without `args_overrides` parses with `None`; `{}` parses (empty is the same as absent); a map with one `Expr` parses and keeps key order (BTreeMap); an entry with a missing member (`body` absent) or an extra member fails; the four required fields still fail when missing.

### T002
Add `#[serde(default)] pub args_overrides: Option<BTreeMap<String, Expr>>` to `RunContext`, with a doc comment: "Argument name to Expr; replaces that argument once evaluated. Steps ignore it until the middleware that evaluates it exists." Keep `Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema`. Fix any construction sites of `RunContext` that break (`grep -rn "RunContext {" crates`).

### T003
Document `Expr` in `expr.rs`: `scheme` says who reads `body` (today `xa11y_stable_id`, `xa11y_selector`, `cel`; `cel` computes a value, the other two look an element up); `kind` is a free `String` saying what comes out, with the documented values `element`, `window`, `string`, `bool`, `json`. Do not make `kind` an enum (owner decision). List only schemes that exist today. Add a test in `expr_tests.rs` that `kind: "json"` and `kind: "bool"` deserialize.

### T004
Schema test (in `run_context_tests.rs`): the `RunContext` schema has `args_overrides` as optional (not in `required`), an object whose values use the `Expr` schema, and a description containing "Argument name to Expr; replaces that argument".

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

The `RunContext` schema changes for every step; the existing `run_cxt` tests in other crates must keep passing. `Expr` has `deny_unknown_fields`, which gives the member validation for free.

## Reviewer guidance

Check that each requirement ref (FR-003, FR-006, FR-009) is covered by a test, that nothing outside the owned files changed, and that the constraints in "Project rules" hold.

## Activity Log

