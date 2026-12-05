---
work_package_id: WP04
title: Docs and regression run
dependencies:
- WP02
- WP03
requirement_refs:
- FR-007
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T014
- T015
- T016
phase: Phase 2
history: []
agent_profile: implementer-ivan
authoritative_surface: docs/drivers/
create_intent: []
execution_mode: code_change
owned_files:
- docs/drivers/step-macros.md
- crates/hf-driver-macros/src/step_doc.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 – Docs and regression run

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

- Docs must match the code: say what exists, mark follow-ups, never promise `cel`. ADR 0007 and `docs/drivers/architecture.md` already describe the hooks (commit `75bedfd`); only touch them to fix a contradiction.
- If a test pins the `STEP_DOC` wording, update the test with the text. No new dependency.
- Read first: `spec.md`, `docs/drivers/step-macros.md`, `docs/drivers/architecture.md`, `docs/adr/0002-cel.md`.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

The docs say: `run_cxt.args_overrides` is evaluated by the driver's `eval_overrides` after `step_turn`; keys must be arguments; errors reject the call; the schemes that exist (`xa11y_selector`, `xa11y_stable_id`, kind `element`) and the ones that do not yet (`cel`, `xa11y_app`, `xa11y_pid`, kinds `window` and `desktop`). No sentence says overrides are ignored. Done when the whole workspace passes.

## Subtasks

### T014
Update `docs/drivers/step-macros.md` ("Target and Expr", "Not decided"): remove "overrides are ignored", describe `eval_overrides`, the call order, the error rules and a scheme table with a built column.

### T015
Update `step_doc.rs` (the paragraph for callers) and its tests to match.

### T016
Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` (NFR-001); note failures that are not from this mission in the Activity Log.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Docs and `STEP_DOC` agree with the code; workspace tests, clippy and format pass.

## Risks

The docs must not describe key validation before WP02 lands in the form the owner chose.

## Reviewer guidance

Check that no sentence says overrides are ignored and that unbuilt schemes are marked as such.

## Activity Log

