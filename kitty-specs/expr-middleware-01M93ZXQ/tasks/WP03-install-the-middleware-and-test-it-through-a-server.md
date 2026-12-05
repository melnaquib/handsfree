---
work_package_id: WP03
title: Install the middleware and test it through a server
dependencies:
- WP02
requirement_refs:
- FR-004
- FR-012
planning_base_branch: feat/expr-middleware
merge_target_branch: feat/expr-middleware
branch_strategy: Planning artifacts for this mission were generated on feat/expr-middleware. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/expr-middleware unless the human explicitly redirects the landing branch.
subtasks:
- T012
- T013
- T014
- T015
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-handeye-core/
create_intent:
- crates/hf-driver/tests/args_overrides_via_server.rs
execution_mode: code_change
owned_files:
- crates/hf-handeye-core/src/lib.rs
- crates/hf-driver/tests/args_overrides_via_server.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP03 – Install the middleware and test it through a server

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
- No `unwrap` or `expect` outside test code. No new dependency (dev-dependencies already in the workspace are fine).
- Owner decisions (ledger): the middleware runs after `CoordMiddleware`; argument names come from the registered tools' input schemas; registries of several drivers are merged and a scheme claimed twice fails the server build.
- Read first: `research.md` R1, R4, R5; `crates/hf-handeye-core/src/lib.rs`; `crates/hf-driver-a11y/tests/middleware_via_server.rs` (the in-memory transport to copy).
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and the tests of the crates you change must pass. Do not edit files outside `owned_files` except a one-line change with a note in the Activity Log.
- Commit only your own files (targeted staging), with the repo's attribution lines.

## Objectives & Success Criteria

`build_handeye_server` installs the middleware after the coordination one and fills `ArgNames` from the built server's tools. A test through a real pmcp server on an in-memory transport proves Stories 1 and 2 end to end. Done when those tests and `cargo test -p hf-handeye-core -p hf-driver` pass.

## Subtasks

### T012
Write failing server tests in `crates/hf-driver/tests/args_overrides_via_server.rs`: a small test server with an echo tool (a `TypedTool` that returns its args) and the `CoordMiddleware` plus the new middleware; cases: override replaces an argument and the echo shows it; no overrides leaves it alone; bad key, `run_cxt` key, unknown scheme, failed evaluator and kind mismatch return an error and the tool did not run; `step_turn` finished before the evaluator ran (shared event log).

### T013
Add a helper in `hf-driver` or in `hf-handeye-core` (choose the smaller change; note it in the Activity Log) that fills an `ArgNames` from a built `Server`'s tools (`Server::get_tool(name)` and `metadata().input_schema`). Check first how to list tool names of a built server (research R4); if pmcp has no list, make `ErasedDriver` return the tool infos it registers.

### T014
In `build_handeye_server`: merge the `expr_registry()` of every driver (a duplicate scheme is a build error), create the `ArgNames` cell and the middleware, add it with `tool_middleware` after the coordination ones, then after `build()` fill the cell. Test that a built server rejects an override on an unknown scheme and still passes calls without overrides.

### T015
Run `cargo test -p hf-driver -p hf-handeye-core -p hf-driver-a11y`, clippy and `cargo fmt --check`; fix what this mission broke.

## Definition of Done

- All subtasks above are marked done with `spec-kitty agent tasks mark-status`.
- Tests exist, failed before the code, and pass now.
- Formatting, clippy and tests of the touched crates pass.

## Risks

The tool schemas exist only after `register()`, the middleware must be added before `build()`: the shared cell is the bridge. A call with overrides before the cell is filled must be rejected, never passed on.

## Reviewer guidance

Check FR-004 (order) has a test that would fail if the priorities were swapped, and that a duplicate scheme between two drivers fails the build.

## Activity Log

