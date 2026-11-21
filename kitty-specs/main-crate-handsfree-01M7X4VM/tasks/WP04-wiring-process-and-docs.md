---
work_package_id: WP04
title: Wire main, process tests and docs
dependencies:
- WP03
requirement_refs:
- C-003
- FR-001
- FR-007
- FR-008
- NFR-001
planning_base_branch: feat/main-crate-handsfree
merge_target_branch: feat/main-crate-handsfree
branch_strategy: Planning artifacts for this mission were generated on feat/main-crate-handsfree. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/main-crate-handsfree unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-main-crate-handsfree-01M7X4VM
base_commit: 4f87e35e5bbdff14312c8a73d1328837d957c59b
created_at: '2026-11-21T01:20:00.977050+00:00'
subtasks:
- T019
- T020
- T021
- T022
- T023
- T024
phase: Phase 4 - Integration
agent: claude
history:
- at: '2026-11-20T20:20:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/main.rs
- crates/handsfree/tests/process.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/main.rs
- crates/handsfree/tests/process.rs
- README.md
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP04 – Wire main, process tests and docs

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

The executable `handsfree` runs everything: HTTP first, stdio spawned, GUI last, with clean shutdown, exit codes and docs (FR-001, FR-007, FR-008, SC-001 to SC-004).

- `main` is a plain function that builds the tokio runtime itself, not `#[tokio::main]` (research R4b), so the main thread stays free for the future GUI.
- Order: `start_mcp_http` (awaited), spawn `start_mcp_stdio`, then `start_gui`. After the GUI hook returns, wait for the stdio task or a stop signal, then stop the HTTP handle.
- Any argument is refused: exit code 2, one line on standard error naming the argument. Busy port: exit code 1 naming the address. Clean stop: exit 0.

## Context & Constraints

- Depends on WP03 (and transitively WP01, WP02). Spec: FR-001, FR-007, FR-008, NFR-001, SC-001..SC-004. Plan: IC-06. Contract: `contracts/process-contract.md`. Quickstart: `quickstart.md`.
- Standard output carries MCP protocol bytes only. All logs go to standard error with the run id (WP02).
- Do not touch the template server crates.

## Subtasks

### T019 – Argument rejection (test first)
1. Tests: no arguments is accepted; any argument (`--help`, `foo`, `-x`) returns `StartError::UnknownArgument(arg)` from `config::parse_args(args)` (add this function to `config.rs` only if WP01 did not; if it must be added there, note it as an out-of-map edit).
2. Keep it standard-library only. No clap (it comes with the settings ticket).

### T020 – Start order and shutdown logic (test first)
The blocking GUI call must not run inside the tokio runtime, so split the work in `lib.rs`:
1. `pub async fn start_servers(cfg: &RunConfig) -> Result<(HttpHandle, JoinHandle<Result<(), StartError>>), StartError>`: awaits `start_mcp_http`, then spawns `start_mcp_stdio` (when `cfg.serve_stdio`).
2. `main` (T021) calls it with `rt.block_on`, then calls `start_gui` on the main thread, then waits.
Tests, with a fake GUI and `serve_stdio = false`: HTTP is bound before the GUI is called, and a busy port fails before the GUI hook is called.

### T021 – Plain `fn main`
0. Create `crates/handsfree/src/main.rs` and add the binary target to `crates/handsfree/Cargo.toml` (`[[bin]] name = "handsfree"`, `path = "src/main.rs"`; a one-line edit of a WP01-owned file, noted in the Activity Log).
1. `fn main() -> std::process::ExitCode`: parse args (exit 2 on error), create `RunId`, `logging::init`, build `tokio::runtime::Runtime`, `rt.block_on(start_servers)`, `start_gui(&PlaceholderGui)` on the main thread, then `rt.block_on` a `select!` over the stdio task result, `tokio::signal::ctrl_c()` and (on unix) SIGTERM. Stop the HTTP handle and return the exit code from the contract.
2. Instrument spawned tasks with `logging::root_span`.
3. Keep `main` short; logic lives in the library.

### T022 – Process tests
One test function in `tests/process.rs` (single function so the fixed port 54321 is never used by two tests at once) using `env!("CARGO_BIN_EXE_handsfree")` and `std::process::Command`:
1. Launch, write `{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}` plus newline to stdin, read standard output lines, and assert **every** line is valid JSON-RPC (NFR-001), and at least one is the response to id 1. Then POST the same request over HTTP to `127.0.0.1:54321` with a raw `TcpStream` and assert `result.tools` is identical to the stdio `result.tools` (FR-004, SC-001).
1b. Signal shutdown (unix only, `#[cfg(unix)]`): launch again, run `kill -TERM <pid>` with `std::process::Command`, and assert exit code 0 within a few seconds and that the port is free afterwards (FR-008).
2. Close stdin and assert exit code 0 within a few seconds (FR-008).
3. Busy port: bind `127.0.0.1:54321` first, launch, assert exit code 1 and that standard error names `127.0.0.1:54321` (SC-003). If the port is already taken on the machine, the test still holds.
4. `handsfree --nope` exits 2 with a message naming `--nope`.
5. Standard error lines written by handsfree contain the run id (pmcp's own lines are excluded by decision).
6. The fixed port 54321 is a known limitation, to be revisited when the testing approach is extended.

### T023 – Docs
1. `README.md`: replace the Quick Start `cargo run -p handsfree --no-gui` and `--mcp-http` lines (those flags do not exist) with the real behaviour from `quickstart.md`. Keep the rest of the README as is. State that log lines from pmcp's internals do not carry the run id.
2. `docs/help/README.md`: add a short "Run handsfree" section (what starts, the default HTTP address, loopback only, how it stops). Add or update the docs index row if a new doc file is added (none expected).

### T024 – Final gate
Run `make quality-gate`. Also run the quickstart by hand once. Verify C-002 and C-004: `git diff <base>..HEAD -- Cargo.toml '**/Cargo.toml' Cargo.lock` shows only the new `handsfree` member and its manifest, with no new external crate; the tool list equals the template's. Record the results in the Activity Log.

## Test Strategy

Process tests launch the real binary but never touch the desktop, so they stay in the quality gate. Use generous timeouts; kill the child in a drop guard so a failing test never leaves a process on port 54321.

## Parallel opportunities, dependencies

Depends on WP03. Last package of the mission.

## Definition of Done

- `cargo run -p handsfree` behaves as the process contract says (exit codes 0, 1, 2).
- Standard output carries only protocol bytes; logs on standard error carry the run id.
- GUI hook is called once, last; stdio EOF stops HTTP and exits 0.
- README and `docs/help/README.md` are accurate; `make quality-gate` passes.

## Risks and reviewer guidance

- The blocking GUI call must not run inside the runtime; the sync `main` is the place for it.
- Process tests are the proof of the stdio EOF assumption from WP03.
- Reviewer: run the quickstart; check that no flag in the README is invented; check C-002 (no new dependency) and C-004 (no new tool or way to act).

## Activity Log

- 2026-11-20T20:20:00Z – system – Prompt generated via /spec-kitty.tasks
