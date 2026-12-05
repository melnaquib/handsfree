---
work_package_id: WP05
title: Docs for overrides and expressions
dependencies:
- WP02
requirement_refs:
- FR-009
planning_base_branch: feat/step-args-or-expr
merge_target_branch: feat/step-args-or-expr
branch_strategy: Planning artifacts for this mission were generated on feat/step-args-or-expr. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/step-args-or-expr unless the human explicitly redirects the landing branch.
subtasks:
- T018
- T019
- T020
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: docs/drivers/
create_intent: []
execution_mode: code_change
owned_files:
- crates/hf-driver-macros/src/step_doc.rs
- crates/hf-driver-macros/src/step_doc_tests.rs
- docs/drivers/step-macros.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP05 – Docs for overrides and expressions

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

Make the generated step docs and `docs/drivers/step-macros.md` explain `scheme`, `kind` and argument overrides truthfully. Done when: docs and generated docs agree; `cargo test -p hf-driver-macros` passes.

## Subtasks

### T018
Update tests in `step_doc_tests.rs` first: the generated docs say that every argument can be replaced through `run_cxt.args_overrides` (argument name to Expr), that the override is ignored for now, and list `scheme` and `kind` as in the `Expr` docs (only schemes that exist today). They no longer say that arguments are replaceable "in the step call" unless that is true.

### T019
Rewrite `STEP_DOC` (and `STEP_DOC` copies, there are two string constants) in `step_doc.rs` to match T018, keeping the `RunContext` bullet.

### T020
Update `docs/drivers/step-macros.md`: the `step_*_input` tags now add `run_cxt` via `step_input`; `RunContext` has `args_overrides`; `Expr` explanation (`cel` computes, id and selector schemes look up; `kind` values); Target is a selector string; a later middleware evaluates overrides. Remove the sentences that say the tags "do nothing yet" for inputs. Link to the contracts in this mission.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests listed in the subtasks exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

The docs must not promise evaluation: overrides are ignored until the middleware exists.

## Reviewer guidance

Check that each requirement ref (FR-009) is covered by a test, that nothing outside the owned files changed, and that the constraints in "Project rules" hold.

## Activity Log

