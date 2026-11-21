---
work_package_id: WP01
title: Foundation, run defaults and GUI hook
dependencies: []
requirement_refs:
- C-001
- C-005
- FR-005
- FR-006
- FR-009
planning_base_branch: feat/main-crate-handsfree
merge_target_branch: feat/main-crate-handsfree
branch_strategy: Planning artifacts for this mission were generated on feat/main-crate-handsfree. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/main-crate-handsfree unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-main-crate-handsfree-01M7X4VM
base_commit: 4f87e35e5bbdff14312c8a73d1328837d957c59b
created_at: '2026-11-21T01:08:46.150572+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
- T006
- T007
phase: Phase 1 - Foundation
agent: claude
history:
- at: '2026-11-20T20:20:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/Cargo.toml
- crates/handsfree/src/lib.rs
- crates/handsfree/src/defaults.rs
- crates/handsfree/src/config.rs
- crates/handsfree/src/error.rs
- crates/handsfree/src/gui.rs
execution_mode: code_change
model: ''
owned_files:
- Cargo.toml
- crates/handsfree/Cargo.toml
- crates/handsfree/src/lib.rs
- crates/handsfree/src/defaults.rs
- crates/handsfree/src/config.rs
- crates/handsfree/src/error.rs
- crates/handsfree/src/gui.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Foundation, run defaults and GUI hook

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Review Feedback

Check the `review_ref` in the Activity Log below or `spec-kitty agent tasks status`. Address every feedback item before declaring this work package done.

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/main-crate-handsfree`
- **Merge target branch**: `feat/main-crate-handsfree`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers and watch it fail.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency. Use only what the workspace `Cargo.toml` already lists (tokio, pmcp, tracing, tracing-subscriber, thiserror, anyhow).
- `make quality-gate` (fmt check, `clippy -- -D warnings`, `cargo test --all-features`) must pass before review. Nothing here drives the desktop, so no `#[ignore]` UI tests are needed.
- Do not edit `crates/hf-handeye-server`, `crates/hf-server-common` or `crates/hf-handeye-core`.
- Stay inside `owned_files`. A small edit outside them (for example one `pub mod` line in `crates/handsfree/src/lib.rs`) is allowed with a one-line rationale in the Activity Log.
- Read first: `kitty-specs/main-crate-handsfree-01M7X4VM/spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/process-contract.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

Create the `handsfree` crate and everything the other work packages build on: the single source of defaults, the run configuration, the error type and the GUI start hook.

- The library crate `handsfree` exists in the workspace and builds (the executable, FR-001, arrives in WP04).
- Defaults live in exactly one place (FR-009). HTTP port 54321, loopback bind, both transports on, GUI hook on (FR-006).
- `StartError` covers the failures the later packages need.
- The GUI hook is a placeholder that is called once; a failure becomes a warning (FR-005).
- Naming: crate and binary are both `handsfree`, the one exception to the `hf-` rule in `docs/naming.md` (C-001).

## Context & Constraints

- Spec: `spec.md` (FR-001, FR-005, FR-006, FR-009, C-001, C-005). Plan: `plan.md` concerns IC-01 and IC-05. Types: `data-model.md`.
- C-005: no options, no environment variables, no settings file. `RunConfig` is built from `Defaults` and nothing else.
- The GUI epic is separate: do not add egui, eframe or any GUI crate.

## Subtasks

### T001 – Crate skeleton and workspace member
1. Add `"crates/handsfree"` to the `members` list in the root `Cargo.toml`.
2. Create `crates/handsfree/Cargo.toml`: `name = "handsfree"`, `version.workspace = true`, `edition.workspace = true`, `rust-version.workspace = true`, `license.workspace = true`, `authors.workspace = true`. Add `[lib]` (path `src/lib.rs`) and `[lints] workspace = true`. Do not add a `[[bin]]` section or a `main.rs`: WP04 creates both (it owns `main.rs`), so this package is library-only.
3. Dependencies, all as `{ workspace = true }`: `tokio`, `pmcp`, `tracing`, `tracing-subscriber`, `thiserror`, plus `hf-handeye-core = { path = "../hf-handeye-core" }`. Do not add anything else.
4. Verify: `cargo check -p handsfree` passes.

### T002 – `Defaults` (test first)
1. In `defaults.rs` write tests first: `Defaults::HTTP_PORT == 54321`, bind address is `127.0.0.1`, `SERVE_STDIO`, `SERVE_HTTP` and `START_GUI` are `true`.
2. Implement constants (preferred) or a `Defaults` struct. One definition per value; nothing else in the crate may repeat a literal like `54321`.

### T003 – `StartError`
In `error.rs` with `thiserror`: `UnknownArgument(String)`, `NotLoopback(SocketAddr)`, `HttpBind { addr: SocketAddr, source: std::io::Error }`, `Server(String)`. Each `Display` message is one line naming the cause (the process contract requires the address and the argument to be named). Test the `Display` strings.

### T004 – `RunConfig` (test first)
1. Tests: `RunConfig::default()` equals the `Defaults` values; a helper `with_http_addr(addr)` and `without_stdio()` exist for tests (port 0 for tests).
2. Implement `RunConfig { http_addr: SocketAddr, serve_stdio: bool, serve_http: bool, start_gui: bool }`, `Default` built only from `Defaults`.

### T005 – GUI hook types (test first)
In `gui.rs`: `GuiError(String)` (thiserror), `trait GuiLauncher { fn start(&self) -> Result<(), GuiError>; }` and `PlaceholderGui` which logs `"GUI not implemented yet (placeholder)"` at info level and returns `Ok(())`.

### T006 – `start_gui` (test first)
1. Signature: `pub fn start_gui(launcher: &dyn GuiLauncher)`. Synchronous on purpose: a real GUI blocks and needs the main thread (research R4b), so it must never become an `async fn` here.
2. Tests with two fakes: a counting launcher (assert `start` is called exactly once) and a failing launcher (assert `start_gui` does not panic or return an error, and logs a warning). Capture the warning with a test subscriber or assert via the return value of a small inner function that reports the outcome.

### T007 – `lib.rs` and gate
`lib.rs` declares `pub mod defaults; pub mod config; pub mod error; pub mod gui;` and re-exports the public items. Later work packages add their own `pub mod` lines. Run `make quality-gate`.

## Test Strategy

Unit tests live in each module (`#[cfg(test)]`). Test code may use `unwrap`/`expect`.

## Parallel opportunities, dependencies

No dependencies. WP02, WP03 and WP04 follow in order.

## Definition of Done

- `cargo check -p handsfree` and `make quality-gate` pass (library only, no binary yet).
- Defaults, `RunConfig`, `StartError`, `PlaceholderGui` and `start_gui` exist with tests written first.
- No literal port number outside `defaults.rs`.
- No dependency was added.

## Risks and reviewer guidance

- The crate is library-only until WP04 adds the `handsfree` binary; do not create `main.rs`.
- Reviewer: check that nothing but `Defaults` knows the port, and that `start_gui` is not async.

## Activity Log

- 2026-11-20T20:20:00Z – system – Prompt generated via /spec-kitty.tasks
