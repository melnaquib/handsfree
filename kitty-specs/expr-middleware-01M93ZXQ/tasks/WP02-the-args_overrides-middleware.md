---
work_package_id: WP02
title: The args_overrides middleware
dependencies:
- WP01
requirement_refs:
- FR-003
- FR-005
- FR-006
- FR-007
- FR-008
- FR-009
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T006
- T007
- T008
- T009
- T010
- T011
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver/src/
create_intent:
- crates/hf-driver/src/args_overrides_middleware.rs
- crates/hf-driver/src/args_overrides_middleware_tests.rs
execution_mode: code_change
owned_files:
- crates/hf-driver/src/args_overrides_middleware.rs
- crates/hf-driver/src/args_overrides_middleware_tests.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 – The args_overrides middleware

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
- No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr`, `PlanExpr` or marker.
- Owner decisions (ledger): the override wins over a sent value; evaluate all, then apply all or none; fail closed with invalid-params errors naming argument, scheme and kind; `run_cxt` stays as it came; argument names come from the tool's input schema minus `run_cxt`; priority 60 (after `CoordMiddleware`).
- Read first: `contracts/args-overrides-middleware.md`, `research.md` R1 to R4, `crates/hf-driver/src/coord_middleware.rs` and its tests (the test style to copy).
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test -p hf-driver` must pass. Do not edit files outside `owned_files` except a one-line change (the `mod` and `pub use` lines in `lib.rs`) with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

`ArgsOverridesMiddleware::new(registry, arg_names)` implements pmcp `ToolMiddleware` and follows the contract. Done when every acceptance scenario of User Stories 1 and 2 that does not need a server has a unit test and passes.

## Subtasks

### T006
Write failing tests in `args_overrides_middleware_tests.rs` (call `on_request` directly, like `coord_middleware_tests.rs`) with fake evaluators and a fake `ArgNames`: no `run_cxt`, null, empty map or non-object `run_cxt` leave the args byte-for-byte unchanged and run no evaluator (FR-009); one override replaces its argument, also when the caller sent a different value; two overrides replace both; an override whose evaluator returns JSON `null` (kind `json`) sets the argument to `null`.

### T007
Failing tests for rejection (FR-005, FR-006, FR-007, FR-008): key not in the tool's arguments; key `run_cxt`; unknown tool name; scheme without evaluator; evaluator error; value that does not fit the kind (number for `string`, string for `bool`, unknown kind); malformed Expr (missing member, extra member); one good plus one bad override leaves the args unchanged and the error names the bad argument, scheme and kind; the valid argument names are listed for a bad key.

### T008
Implement `ArgNames` (shared cell, `Clone`): `new()`, `set_tool(name, impl IntoIterator<Item = String>)`, `from_schema(&Value) -> BTreeSet<String>` (the `properties` keys minus `run_cxt`), lookup by tool name.

### T009
Implement `ArgsOverridesMiddleware` and its `ToolMiddleware` impl following `contracts/args-overrides-middleware.md`: `priority()` returns 60; `on_request` validates, evaluates in key order, checks kinds in one function, then applies. Errors via pmcp's invalid-params constructor.

### T010
Add the one-line `mod args_overrides_middleware;` and `pub use` of `ArgsOverridesMiddleware`, `ArgNames` in `lib.rs`.

### T011
Test `priority()` is above `CoordMiddleware`'s and that two clones of `ArgNames` share state.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now; every error case of User Story 2 has a test.
- Formatting, clippy and tests of `hf-driver` pass.

## Risks

pmcp's error constructor and how the error reaches the client are checked in WP03's server test; if the constructor name differs in 2.23, fix it here. Do not read the argument type from the schema (research R2).

## Reviewer guidance

Check FR-003, FR-005 to FR-009 are each covered by a test, nothing is applied before every override passed, and `run_cxt` is untouched in the output.

## Activity Log

