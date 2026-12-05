---
work_package_id: WP05
title: Docs for applied overrides
dependencies:
- WP03
- WP04
requirement_refs:
- FR-013
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T021
- T022
- T023
phase: Phase 2
history: []
agent_profile: implementer-ivan
authoritative_surface: docs/drivers/
create_intent: []
execution_mode: code_change
owned_files:
- docs/drivers/step-macros.md
- crates/hf-driver-macros/src/step_doc.rs
- docs/adr/0007-drivers-as-in-process-mcp-servers.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP05 – Docs for applied overrides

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

- Docs must match the code: say what exists, mark what is a follow-up, never promise `cel`.
- No new dependency. Do not rename anything. If a doc-string test pins the `STEP_DOC` wording, update the test with the text.
- Read first: `spec.md`, `docs/drivers/step-macros.md` (as changed by mission step-args-or-expr), `docs/adr/0002-cel.md`, `docs/adr/0007-drivers-as-in-process-mcp-servers.md`.
- `cargo fmt`, clippy and `cargo test -p hf-driver-macros` must pass. Commit only your own files, with the repo's attribution lines.

## Objectives & Success Criteria

The docs say: overrides in `run_cxt.args_overrides` are evaluated by the override middleware and replace arguments; keys must be arguments; errors reject the call; the schemes that exist (`xa11y_selector`, `xa11y_stable_id`, kind `element`) and the ones that do not yet (`cel`, `xa11y_app`, `xa11y_pid`, kinds `window` and `desktop`).

## Subtasks

### T021
Update `docs/drivers/step-macros.md`: the "Target and Expr" and "Not decided" sections (remove "overrides are ignored", describe the middleware, the order after `CoordMiddleware`, the error rules and the scheme table with a built/not built column).

### T022
Update `step_doc.rs` so the paragraph that tells a caller how `Expr` and overrides work no longer says overrides are ignored; update its tests.

### T023
Add a short section to `docs/adr/0007-drivers-as-in-process-mcp-servers.md` call flow: the override middleware next to `CoordMiddleware`. Last, run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` (NFR-001); note failures that are not from this mission in the Activity Log.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Docs and the `STEP_DOC` text agree with the code; tests pass.

## Risks

Editing the ADR: only append to the call flow, do not change decisions. If a decision seems to change, stop and note it in the Activity Log.

## Reviewer guidance

Check that no sentence says overrides are ignored, and that the unbuilt schemes are marked as such.

## Activity Log

