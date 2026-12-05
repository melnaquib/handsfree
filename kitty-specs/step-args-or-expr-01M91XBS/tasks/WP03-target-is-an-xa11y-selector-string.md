---
work_package_id: WP03
title: Target is an xa11y selector string
dependencies: []
requirement_refs:
- FR-007
planning_base_branch: feat/step-args-or-expr
merge_target_branch: feat/step-args-or-expr
branch_strategy: Planning artifacts for this mission were generated on feat/step-args-or-expr. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/step-args-or-expr unless the human explicitly redirects the landing branch.
subtasks:
- T010
- T011
- T012
- T013
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/tests/target.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/target.rs
- crates/hf-driver-a11y/src/steps.rs
- crates/hf-driver-a11y/tests/steps.rs
- crates/hf-driver-a11y/tests/common_steps.rs
- crates/hf-driver-a11y/tests/target.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 – Target is an xa11y selector string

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

Make `Target` a plain string, an xa11y selector, that the step passes to xa11y; the `Element` and `Expr` variants go. Done when: `cargo test -p hf-driver-a11y` passes (apart from WP04's files); no `Element` or `Expr` variant remains in `Target`.

## Subtasks

### T010
Investigate and write down in the Activity Log which xa11y root the step should call `locator(selector)` on: read `xa11y-core-0.16.1/src/app.rs`, `shell.rs`, `selector.rs` and `mock.rs`. Choose the simplest correct way to search from the system root (for example iterate `App::list_with(provider)` and `app.locator(selector)`, or a system-root locator if one exists). Real selectors, like `window[name="x"]` or `[stable_id="btn-back"]`, must work on xa11y's mock tree (`xa11y` with feature `test-support`, already a dev-dependency).

### T011
Write failing tests in `tests/target.rs` over the mock tree: a stable id selector finds the right element; a selector that matches nothing returns a clear step error; a selector that matches several is an error that says so (an action must not pick one silently); `Target` deserializes from a JSON string and its schema is a string; an `Expr` object is rejected as an invalid argument.

### T012
Rewrite `target.rs`: `Target` is a newtype over `String` (`Deserialize` from a JSON string, `JsonSchema` as a string with a description "xa11y selector, for example a stable id selector", `FromStr`, `Display`). Add a method that resolves it to an `Element` through xa11y using the root chosen in T010 and returns `StepError` values for no match and for several matches. Remove the `Element` and `Expr` variants, `From<Element>`, and the `hf_core::Expr` import.

### T013
Update `steps.rs` (`input.window.element()?` and the other ten call sites) to the new resolve method, and update `tests/steps.rs` and `tests/common_steps.rs` to build targets from selector strings over the mock tree instead of live elements. Behaviour of each step must not change.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

Which xa11y root to search from is the main unknown (T010). A bare `*` from the system root is costly; do not search more than the selector needs. Ambiguity must be an error, never a silent first match.

## Reviewer guidance

Check that each requirement ref (FR-007) is covered by a test, that nothing outside the owned files changed, and that the constraints in "Project rules" hold.

## Activity Log

