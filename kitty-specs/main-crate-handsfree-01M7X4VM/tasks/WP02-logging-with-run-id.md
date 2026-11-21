---
work_package_id: WP02
title: Logging to standard error with a run id
dependencies:
- WP01
requirement_refs:
- NFR-001
- NFR-003
planning_base_branch: feat/main-crate-handsfree
merge_target_branch: feat/main-crate-handsfree
branch_strategy: Planning artifacts for this mission were generated on feat/main-crate-handsfree. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/main-crate-handsfree unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-main-crate-handsfree-01M7X4VM
base_commit: 4f87e35e5bbdff14312c8a73d1328837d957c59b
created_at: '2026-11-21T01:12:28.003555+00:00'
subtasks:
- T008
- T009
- T010
- T011
- T025
phase: Phase 2 - Foundation services
agent: claude
history:
- at: '2026-11-20T20:20:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/logging.rs
- crates/handsfree/tests/logging.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/logging.rs
- crates/handsfree/tests/logging.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Logging to standard error with a run id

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

All log output goes to standard error, and every record carries a run id (NFR-001, NFR-003).

- Logs never touch standard output, because standard output carries MCP protocol bytes only when stdio is served.
- 100% of log records emitted by handsfree's own code carry the run id field. Records from inside pmcp are out of scope (its logging is not configurable; the owner decided to leave it alone). No record contains a secret.

## Context & Constraints

- Depends on WP01 (crate exists). Spec: NFR-001, NFR-003. Plan: IC-02. Research: R2 (the template `init_logging` writes to standard output — do **not** reuse it) and R6 (run id without a new dependency).
- No new dependency: no uuid or ulid crate.
- Tracing spans do not follow `tokio::spawn` automatically. The wiring in WP04 instruments each task handsfree spawns with the root span; this package provides the span and the subscriber, and tests that the field appears. Tasks pmcp spawns internally are not covered, by decision.

## Subtasks

### T008 – `RunId` (test first)
1. Tests: two calls return different ids; the id is non-empty lowercase hex; its format is stable (for example `<pid hex>-<nanos hex>`).
2. Implement `RunId::new()` from `std::process::id()` and `SystemTime::now()` nanoseconds. Provide `as_str()` and `Display`.

### T009 – Subscriber writing to standard error
1. `pub fn init(run_id: &RunId) -> Result<(), StartError>` installs a `tracing_subscriber` fmt layer with `.with_writer(std::io::stderr)`, `.with_current_span(true)`, `.with_span_list(false)` and JSON or plain output (plain with `run_id=` is fine; pick one and document it). Respect `RUST_LOG` through `EnvFilter` with a default of `info`.
2. Also provide `init_with_writer(run_id, make_writer)` used by tests; `init` calls it with stderr. Production code must only ever call `init`.
3. Create the root span `run{run_id=...}` and return a guard or a `Span` handle that WP04 uses to instrument spawned tasks. Expose `pub fn root_span(run_id: &RunId) -> tracing::Span`.

### T010 – Every record carries the run id (test)
In `tests/logging.rs`: install a subscriber writing into a shared in-memory buffer, emit records from the main thread and from a `tokio::spawn`ed task instrumented with `root_span`, and assert every captured line contains the run id. Use `tracing::subscriber::with_default` so tests do not fight over the global subscriber.

### T025 – No secrets in logs (test)
In `tests/logging.rs`: set an environment variable holding a sentinel secret (for example `HF_TEST_SECRET=s3cr3t-sentinel`), emit the records handsfree's startup path produces (run id, address, port, error text), and assert the sentinel never appears in the captured output. Add a doc comment on `init` listing what may be logged (run id, addresses, ports, error text) and nothing else.

### T011 – Nothing on standard output (test)
Assert `init` is wired to `std::io::stderr` (for example a function `writer_target()` returning an enum value, tested), and that a record logged through `init_with_writer` with a buffer writer never writes anywhere else. Add a doc comment on `init` stating that standard output is reserved for MCP.

## Test Strategy

Integration test file `tests/logging.rs` plus unit tests in `logging.rs`. Add `pub mod logging;` to `crates/handsfree/src/lib.rs` (one-line edit outside `owned_files`; note it in the Activity Log).

## Parallel opportunities, dependencies

Depends on WP01. WP03 depends on this package (kept sequential because both edit `lib.rs`).

## Definition of Done

- Every captured record has the run id, including records from spawned tasks.
- `init` writes only to standard error.
- `make quality-gate` passes; no dependency added.

## Risks and reviewer guidance

- Spans and `tokio::spawn`: the test must include a spawned, instrumented task, otherwise it passes while production loses the field. pmcp-internal records are excluded by decision.
- Reviewer: grep for any use of `println!`, `std::io::stdout` or the default fmt writer.

## Activity Log

- 2026-11-20T20:20:00Z – system – Prompt generated via /spec-kitty.tasks
