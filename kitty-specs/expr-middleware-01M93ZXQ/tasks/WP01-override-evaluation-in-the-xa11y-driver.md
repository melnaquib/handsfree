---
work_package_id: WP01
title: Override evaluation in the xa11y driver
dependencies: []
requirement_refs:
- FR-001
- FR-003
- FR-004
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T001
- T002
- T003
- T004
- T005
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/overrides.rs
- crates/hf-driver-a11y/src/overrides_tests.rs
- crates/hf-driver-a11y/tests/overrides_via_server.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/overrides.rs
- crates/hf-driver-a11y/src/overrides_tests.rs
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/overrides_via_server.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 – Override evaluation in the xa11y driver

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
- No `unwrap` or `expect` outside test code. No new dependency. No `OrExpr`, `PlanExpr` or marker; step inputs stay plain JSON; `Expr.kind` stays a `String`.
- The design is built (commits `dce0dde`, `75bedfd`, `2db006c`): one `CoordMiddleware` calls the driver's `eval_overrides(args, run_cxt)` after `step_turn`. There is no evaluator registry and no per-scheme trait; the driver evaluates inside `eval_overrides`. Do not change `hf-driver`.
- Read first: `spec.md`, `plan.md`, `research.md`, `contracts/eval-overrides.md`, `contracts/driver-hooks.md`, `crates/hf-driver/src/{coord_middleware.rs,lib.rs,error.rs}`, `crates/hf-driver-a11y/src/driver.rs`, `crates/hf-driver-a11y/tests/coord_hooks.rs`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test -p hf-driver-a11y` must pass. Do not edit files outside `owned_files` except one-line changes (`mod` lines in `lib.rs`) with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

The xa11y driver's `eval_overrides` follows `contracts/eval-overrides.md` steps 1, 2, 4, 5 and 6 (key checks are WP02). Done when the cases of User Stories 1 and 2 that do not need key validation pass, through a real server.

## Subtasks

### T001
Write failing unit tests in `overrides_tests.rs` with a test-only scheme (for example `test_upper` returning the uppercased body, kind `string`): no `run_cxt`, null, no `args_overrides`, null or empty map return the args byte for byte; one override replaces its argument, also when the caller sent another value; two overrides replace both; a `null` value (kind `json`) sets the argument to `null`.

### T002
Failing tests for rejection: unsupported scheme (names the scheme); evaluation failure; value that does not fit the kind (number for `string`, string for `bool`, unknown kind); malformed Expr (missing and extra member); one good plus one bad override returns an error and the input args are unchanged; every error names argument, scheme and kind.

### T003
Implement `overrides.rs`: `eval_overrides(args, run_cxt) -> Result<Value, StepError>` with a small scheme table (scheme name to a sync function `fn(&Expr) -> Result<Value, String>`; schemes are added by WP03), the kind check in one function, and the all-or-none apply on a copy. Check how `StepError` carries a message (`error.rs`); add a variant only if none fits and note it.

### T004
Make `A11yDriver::eval_overrides` call it (override the trait default in `driver.rs`); keep `step_turn` and `report_progress` as they are.

### T005
Write `tests/overrides_via_server.rs`: through a real server with `run_cxt.driver_id` equal to `xa11y`, a call with a bad override fails before the step runs, a call without `run_cxt` is untouched, and a call with a driver id nobody has is untouched (each coordinated call waits for the 5 s `step_turn` stub; keep the number of such calls small or use a short-delay test hook if the driver offers one).

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now.
- Formatting, clippy and tests of `hf-driver-a11y` pass.

## Risks

The 5 s `step_turn` makes server tests slow; prefer unit tests and one or two server tests. The test-only scheme must not ship in the real table.

## Reviewer guidance

Check FR-001, FR-003 and FR-004 each have a test, nothing is applied unless every override passed, and `hf-driver` is untouched.

## Activity Log

