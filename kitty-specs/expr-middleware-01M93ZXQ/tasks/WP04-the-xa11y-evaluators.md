---
work_package_id: WP04
title: The xa11y evaluators
dependencies:
- WP01
- WP03
requirement_refs:
- FR-010
- FR-011
- FR-012
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T016
- T017
- T018
- T019
- T020
phase: Phase 2
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/expr_eval.rs
- crates/hf-driver-a11y/src/expr_eval_tests.rs
- crates/hf-driver-a11y/tests/overrides_via_server.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/expr_eval.rs
- crates/hf-driver-a11y/src/expr_eval_tests.rs
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/overrides_via_server.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP04 – The xa11y evaluators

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
- No `unwrap` or `expect` outside test code. No new dependency.
- Owner decisions (ledger): an element-kind evaluator only produces a selector string; it never looks the element up. Only kind `element` for `xa11y_selector` and `xa11y_stable_id`; `window` and `desktop` stay unsupported until the deferred decision is answered; `xa11y_app`, `xa11y_pid` and `cel` are NOT in this mission.
- Facts: xa11y selectors are CSS-like strings, a stable id is `[stable_id="..."]`, `Selector::parse` is in `xa11y-core` `selector.rs`; `Target` is a plain selector string that steps resolve.
- Read first: `research.md` R6, R7; `contracts/expr-evaluator.md`; `crates/hf-driver-a11y/src/driver.rs`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test -p hf-driver-a11y` must pass. Do not edit files outside `owned_files` except a one-line change (`mod expr_eval;` in `lib.rs`) with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

The a11y driver's `expr_registry()` holds `xa11y_selector` and `xa11y_stable_id`; an override for a `Target` argument through the a11y server reaches the step as the produced selector string. Done when the tests of Story 3 pass.

## Subtasks

### T016
Write failing tests in `expr_eval_tests.rs`: `xa11y_selector` with kind `element` returns the body unchanged for a valid selector (`button[name="OK"]`); an unparsable body fails with the parser message; `xa11y_stable_id` returns `[stable_id="abc\"1"]` for body `abc"1` and the result parses as an xa11y selector; a body with a backslash is escaped; kind `bool`, `window` or `desktop` gives `UnsupportedKind`.

### T017
Implement `Xa11ySelectorEval` and `Xa11yStableIdEval` in `expr_eval.rs` (check the escaping rules of xa11y string literals in `selector.rs` first).

### T018
Make `A11yDriver::expr_registry()` return a registry with both evaluators.

### T019
Write `tests/overrides_via_server.rs`: through a real server with the coordination and override middleware (copy the transport of `middleware_via_server.rs`), call a step with an override for its target; assert the step received the selector (use the mock tree of xa11y `test-support`, or check the error text that names the selector if the step fails to find it). Needs the prerequisite mission merged (Target is a string).

### T020
Run `cargo test -p hf-driver-a11y`, clippy and `cargo fmt --check`.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now.
- Formatting, clippy and tests of `hf-driver-a11y` pass.

## Risks

Escaping: a stable id with a quote must not break out of the attribute value; the test with `abc"1` and a parse of the result proves it.

## Reviewer guidance

Check FR-010 and FR-011 each have a test, the evaluators do not touch the accessibility tree, and no `cel`, `xa11y_app` or `xa11y_pid` code was added.

## Activity Log

