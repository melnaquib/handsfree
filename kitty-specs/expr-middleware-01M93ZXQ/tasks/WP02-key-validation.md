---
work_package_id: WP02
title: Key validation
dependencies:
- WP01
requirement_refs:
- FR-007
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T006
- T007
- T008
- T009
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver/src/
create_intent:
- crates/hf-driver/src/override_keys.rs
- crates/hf-driver/src/override_keys_tests.rs
- crates/hf-driver-a11y/tests/override_keys_via_server.rs
execution_mode: code_change
owned_files:
- crates/hf-driver/src/override_keys.rs
- crates/hf-driver/src/override_keys_tests.rs
- crates/hf-driver-a11y/tests/override_keys_via_server.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 – Key validation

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

## BLOCKED: open decision

Who validates override keys and where the argument names come from is a deferred decision (`01M944TSZBXS4S0KZWJCQ442XT`, marker in `spec.md`). Do not start before the owner chooses:

- **Option A**: a shared helper in `hf-driver` that a driver calls from `eval_overrides`, taking the tool's argument names. The owned files above fit this option.
- **Option B**: a driver-level `eval_expr` hook, with the generic mechanics (key check, kind check, all or none) in `CoordMiddleware`. This changes the first slice (`coord_middleware.rs`, `lib.rs`) and WP01's `overrides.rs`; re-plan the owned files first.

When the owner answers, resolve the decision with `spec-kitty agent decision resolve` and update this prompt.

## Project rules that apply to every subtask

- Test first (directive 034). No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr` or `PlanExpr`.
- Names come from the tool's input schema `properties` minus `run_cxt`; no second list of argument names.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and the tests of the changed crates must pass. One-line edits outside `owned_files` (a `mod` line, a call in `overrides.rs`) need a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

An override key that is not an argument of the step, or is `run_cxt`, rejects the call before the step with an error that names the key and lists the valid arguments. Done when User Story 2 scenarios 1 and 2 pass through a real server.

## Subtasks (written for option A)

### T006
Failing tests for the helper: valid keys pass; unknown key fails with the key and the sorted list of valid arguments; `run_cxt` key fails; empty map passes; argument names are taken from an input schema value (`properties` minus `run_cxt`).

### T007
Implement `override_keys.rs` (`argument_names(&Value) -> BTreeSet<String>`, `check_keys(&BTreeSet<String>, &BTreeMap<String, Expr>) -> Result<(), String>`); one-line `mod` and `pub use` in `hf-driver/src/lib.rs`.

### T008
Find how the argument names reach `eval_overrides` (it gets no tool name today): research how the driver can read the tool schemas (a closure capturing the registered tool infos, or a hook parameter) and implement the smallest change; note it in the Activity Log.

### T009
Call the check from the xa11y driver's `eval_overrides` (one line in `overrides.rs`) and add `override_keys_via_server.rs` covering unknown key, `run_cxt` key and the error text.

## Definition of Done

- The decision is resolved; all subtasks are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; formatting, clippy and tests of `hf-driver` and `hf-driver-a11y` pass.

## Risks

`eval_overrides` has no tool name, so option A needs a signature or capture change in the first slice's hook; option B has the tool name but changes the built hooks.

## Reviewer guidance

Check FR-007 has a test per rejection case and the argument names have one source.

## Activity Log

