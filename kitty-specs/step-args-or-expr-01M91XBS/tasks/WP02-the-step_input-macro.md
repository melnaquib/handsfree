---
work_package_id: WP02
title: The step_input macro
dependencies:
- WP01
requirement_refs:
- FR-001
- FR-002
- FR-004
planning_base_branch: feat/step-args-or-expr
merge_target_branch: feat/step-args-or-expr
branch_strategy: Planning artifacts for this mission were generated on feat/step-args-or-expr. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/step-args-or-expr unless the human explicitly redirects the landing branch.
subtasks:
- T005
- T006
- T007
- T008
- T009
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-macros/
create_intent:
- crates/hf-driver-macros/src/step_input.rs
- crates/hf-driver-macros/src/step_input_tests.rs
- crates/hf-driver-macros/tests/step_input.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-macros/src/step_input.rs
- crates/hf-driver-macros/src/step_input_tests.rs
- crates/hf-driver-macros/src/step_io.rs
- crates/hf-driver-macros/src/lib.rs
- crates/hf-driver-macros/tests/tag.rs
- crates/hf-driver-macros/tests/step_input.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 – The step_input macro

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

Add `step_input`, called by `step_read_input` and `step_act_input`, which appends `run_cxt: Option<::hf_core::RunContext>` as the last field of a step input struct. Done when: `cargo test -p hf-driver-macros` and clippy with `-D warnings` pass; the schema test shows `run_cxt` last.

## Subtasks

### T005
Write failing tests in `step_input_tests.rs` (token-level, like `driver_tests.rs`): a struct with fields gets `run_cxt` appended last with the doc line "Only set when the step runs as part of a plan."; a struct with no fields gets it as its only field; a struct that already has `run_cxt` fails with a message containing the struct name and `run_cxt`; a tuple struct, a unit struct and an enum fail with a message naming the item.

### T006
Implement `step_input.rs` using `venial` (already a dependency): parse the item, require a struct with named fields, reject an existing `run_cxt`, append the field `pub run_cxt: Option<::hf_core::RunContext>` with the `#[doc]`, return the tokens. Errors go through `darling::Error` or `compile_error!` like the other macros, spanning the struct.

### T007
Make `step_io.rs` call `step_input` for `step_read_input` and `step_act_input`; the two output tags stay no-ops. Keep one shared `step_io` function if it stays simple, or split input and output; do not duplicate the logic.

### T008
Update the crate docs in `lib.rs`: the tags `step_read_input` and `step_act_input` now add `run_cxt` (via `step_input`); outputs still do nothing. Add `mod step_input;`. Update the docs on the four `#[proc_macro_attribute]` functions.

### T009
Integration test `tests/step_input.rs` (needs `hf-core`, `serde`, `schemars` as dev-dependencies, which already exist): a struct tagged above `#[derive(Deserialize, JsonSchema)]` deserializes with and without `run_cxt`, its schema lists `run_cxt` last and not in `required`, and `run_cxt.args_overrides` accepts an `Expr` map. Existing `tests/tag.rs` must still pass.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

An attribute macro runs before the `#[derive]` that follows it: the tag must be written above the derives (the integration test proves it). The generated path `::hf_core::RunContext` needs the using crate to depend on `hf-core`.

## Reviewer guidance

Check that each requirement ref (FR-001, FR-002, FR-004) is covered by a test, that nothing outside the owned files changed, and that the constraints in "Project rules" hold.

## Activity Log

