---
work_package_id: WP04
title: Migrate a11y step inputs to the tags
dependencies:
- WP01
- WP02
- WP03
requirement_refs:
- FR-005
- FR-008
planning_base_branch: feat/step-args-or-expr
merge_target_branch: feat/step-args-or-expr
branch_strategy: Planning artifacts for this mission were generated on feat/step-args-or-expr. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/step-args-or-expr unless the human explicitly redirects the landing branch.
subtasks:
- T014
- T015
- T016
- T017
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/tests/run_cxt.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/steps_read.rs
- crates/hf-driver-a11y/src/steps_act.rs
- crates/hf-driver-a11y/tests/tools.rs
- crates/hf-driver-a11y/tests/middleware_via_server.rs
- crates/hf-driver-a11y/tests/run_cxt.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 – Migrate a11y step inputs to the tags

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

Remove the hand-written `run_cxt` from all 15 step inputs and prove through a real server that `run_cxt` is last and `args_overrides` is ignored. Done when: all workspace tests pass; zero `run_cxt` field declarations remain in `steps_read.rs` and `steps_act.rs`.

## Subtasks

### T014
Write failing tests first in `tests/run_cxt.rs`: for every step tool the schema's last property is `run_cxt` and `required` never contains it (NFR-003); the `run_cxt` schema has `args_overrides`; a call with `args_overrides` runs the step with the arguments as sent (FR-005). Use the pattern of `tests/tools.rs` and `tests/middleware_via_server.rs`.

### T015
Delete the `run_cxt: Option<RunContext>` field (and its doc comment) from the 15 input structs in `steps_read.rs` and `steps_act.rs`; the `#[step_read_input]`/`#[step_act_input]` tags must stay above the derives. Remove the now unused `use hf_core::RunContext;` lines.

### T016
Fix tests that listed `run_cxt` by hand: `tests/tools.rs` (`run_cxt` last) and `tests/middleware_via_server.rs` must still pass; `grep -rn "run_cxt: None"` sites keep compiling because the macro adds the field.

### T017
Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check`; fix what this mission broke. If a failure is not from this mission, note it in the Activity Log instead of fixing it.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

Depends on WP01, WP02 and WP03 compiling together; resolve merge friction in `tests/` carefully. Tests that build inputs with `run_cxt: None` keep working because the field is added, not removed.

## Reviewer guidance

Check that each requirement ref (FR-005, FR-008) is covered by a test, that nothing outside the owned files changed, and that the constraints in "Project rules" hold.

## Activity Log

