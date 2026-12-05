---
work_package_id: WP03
title: The xa11y schemes
dependencies:
- WP01
requirement_refs:
- FR-005
- FR-006
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T010
- T011
- T012
- T013
phase: Phase 2
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/xa11y_exprs.rs
- crates/hf-driver-a11y/src/xa11y_exprs_tests.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/xa11y_exprs.rs
- crates/hf-driver-a11y/src/xa11y_exprs_tests.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 – The xa11y schemes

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

- Test first (directive 034). No `unwrap` or `expect` outside test code. No new dependency.
- Decisions: an element-kind evaluation only produces a selector string and never looks the element up; only kind `element`; kinds `window` and `desktop` stay unsupported (deferred decision); `xa11y_app`, `xa11y_pid` and `cel` are NOT in this mission.
- Facts: xa11y selectors are CSS-like strings; a stable id is `[stable_id="..."]`; the parser is `Selector::parse` in `xa11y-core` `selector.rs`; `Target` is a plain selector string the steps resolve.
- Read first: `research.md` R5, `data-model.md`, `crates/hf-driver-a11y/src/overrides.rs` (WP01's scheme table).
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test -p hf-driver-a11y` must pass. One-line edits outside `owned_files` (the `mod` line in `lib.rs`, two entries in the scheme table of `overrides.rs`) need a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

`eval_overrides` supports `xa11y_selector` and `xa11y_stable_id`, kind `element`. Done when User Story 3 passes.

## Subtasks

### T010
Failing tests in `xa11y_exprs_tests.rs`: `xa11y_selector` returns `button[name="OK"]` unchanged; an unparsable body fails with the parser message; `xa11y_stable_id` returns `[stable_id="abc\"1"]` for body `abc"1`; the result parses as an xa11y selector; a backslash is escaped; kinds `bool`, `window`, `desktop` and `json` fail as unsupported.

### T011
Implement the two functions in `xa11y_exprs.rs` (check the string-literal escaping rules in `selector.rs` first).

### T012
Add both to the scheme table of `overrides.rs` (one line each) and a test that `eval_overrides` replaces a `target` argument with the stable id selector.

### T013
Run `cargo test -p hf-driver-a11y`, clippy and `cargo fmt --check`.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests pass.

## Risks

Escaping: a stable id with a quote must not break out of the attribute value; the `abc"1` test with a parse of the result proves it.

## Reviewer guidance

Check FR-005 and FR-006 each have tests, nothing touches the accessibility tree, and no `cel`, `xa11y_app` or `xa11y_pid` code was added.

## Activity Log

