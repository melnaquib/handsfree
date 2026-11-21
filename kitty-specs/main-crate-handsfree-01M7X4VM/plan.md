# Implementation Plan: Main crate handsfree

**Branch**: `feat/main-crate-handsfree` | **Date**: 2026-11-20 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/main-crate-handsfree-01M7X4VM/spec.md`

Branch contract: current branch `feat/main-crate-handsfree`; planning base `feat/main-crate-handsfree`; final merge target `feat/main-crate-handsfree`; the current branch matches the target.

## Summary

Add a workspace crate `handsfree` that builds one executable. `main` calls three functions in order: `async start_mcp_http` (binds an HTTP MCP server on loopback, default port 54321, and returns a handle), `async start_mcp_stdio` (spawned as a task; serves MCP over stdio until stdin closes) and, last, synchronous `start_gui` (a placeholder that is called once; it stays sync and last because a real GUI blocks and needs the main thread). `main` is a plain `fn main` that builds the tokio runtime itself, so the main thread stays free for the future GUI; it then waits on the stdio task or a stop signal and stops the HTTP handle. Both transports use servers built from the same function, so they expose the same tools. Everything runs by default; no option, environment variable or settings file exists yet. The template server crates stay unchanged.

Key decisions are in [research.md](research.md): two server instances (R1), a new loopback HTTP start instead of the template's `run_http` (R2), servers-first, GUI-last startup order (R4), standard-library argument rejection (R5), run id as a tracing span field on handsfree's own records, pmcp internals left alone (R6).

## Technical Context

**Language/Version**: Rust 1.100.0 (pinned in `rust-toolchain.toml`), edition from the workspace
**Primary Dependencies**: existing workspace dependencies only: `pmcp` 2.23 (stdio, `StreamableHttpServer`), `tokio`, `tracing`, `tracing-subscriber`, `thiserror`, `anyhow`, plus the workspace crate `hf-handeye-core` (for `build_handeye_server`). `hf-server-common` is not a dependency. No new dependency.
**Storage**: N/A
**Testing**: `cargo test` unit tests in the library; integration tests that launch the binary (stdio purity, exit codes, busy port) and tests that start the HTTP side on port 0. Nothing drives the desktop, so all run in `make quality-gate`. Test code may use `unwrap`/`expect` (clippy config allows it in tests).
**Target Platform**: Linux first; Mac and Windows are not blocked (no platform API is used)
**Project Type**: single workspace; one new binary-plus-library crate
**Performance Goals**: none set (charter: no global latency target)
**Constraints**: loopback only; standard output carries protocol bytes only; no `unwrap`/`expect` in non-test code; no new crate or dependency without owner approval
**Scale/Scope**: one process, one local user; about 300 lines plus tests

## Charter Check

*GATE: passed before research; re-checked after design.*

| Rule | Status |
|---|---|
| Spec first, then types, then a failing test, then code | Plan orders tasks so each concern starts with its test. |
| `make quality-gate` passes; UI tests excluded | No UI test is needed. |
| No `unwrap`/`expect` outside tests | Errors are `StartError` values. |
| New crate or dependency needs the owner | The `handsfree` crate was named by the owner in the ticket; no dependency added. |
| Default deny; local only; remote opt-in | HTTP binds loopback with localhost origins. The template's `0.0.0.0` / any-origin start is not reused (research R2). |
| Docs updated with the change | `docs/help/` and `README.md` quick start updated (IC-06). |
| ADR conflicts | None. ADR 0003 and 0006 are not touched. |

## Project Structure

### Documentation (this mission)

```
kitty-specs/main-crate-handsfree-01M7X4VM/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/process-contract.md
└── tasks.md             # created later by /spec-kitty.tasks
```

### Source Code (repository root)

```
crates/handsfree/
├── Cargo.toml                    # name = "handsfree", bin = "handsfree"
├── src/
│   ├── main.rs                   # plain fn main (not #[tokio::main]): args, logging, builds the tokio runtime, exit code
│   ├── lib.rs                    # run(): calls the three start functions, owns shutdown
│   ├── defaults.rs               # Defaults (single source, FR-009)
│   ├── config.rs                 # RunConfig, argument rejection
│   ├── gui.rs                    # start_gui(), GuiLauncher, PlaceholderGui
│   ├── http.rs                   # start_mcp_http(): loopback StreamableHttpServer
│   ├── stdio.rs                  # start_mcp_stdio(): second server, run_stdio
│   ├── logging.rs                # stderr logging, RunId span
│   └── error.rs                  # StartError
└── tests/
    ├── stdio_process.rs          # launches the binary
    └── http_serve.rs             # lib on port 0
Cargo.toml                        # add "crates/handsfree" to workspace members
```

The existing `hf-handeye-server` binary stays until the new executable is at parity (spec assumption).

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | Crate skeleton, `Defaults`, `RunConfig`, `StartError`, workspace member | FR-001, FR-006, FR-009, C-001 | Start here; everything else depends on it. |
| IC-02 | Logging to stderr with run id span; test that every record has the run id and stdout stays empty of logs | NFR-001, NFR-003 | Independent of IC-03 and IC-04 once IC-01 exists. |
| IC-03 | `start_mcp_http`: loopback HTTP start from a fresh server; port 0 for tests; busy-port error; refuses any non-loopback address itself (`StartError::NotLoopback`) | FR-003, FR-007, NFR-002 | The loopback rule is enforced in the function, so no caller or test helper can bypass it. |
| IC-04 | `start_mcp_stdio`: stdio serving from a second server; process test for protocol-only stdout and EOF shutdown | FR-002, FR-004, FR-008, NFR-001 | Needs IC-01 and IC-02. |
| IC-05 | `start_gui`: GUI hook trait, placeholder, called once, failure becomes a warning | FR-005 | Small; parallel with IC-03. |
| IC-06 | `run()` and `main` wiring (call `start_mcp_http`, spawn `start_mcp_stdio`, then `start_gui`; shutdown), argument rejection, exit codes, README and `docs/help/` update, quality gate | FR-007, FR-008, SC-001..SC-004 | Last; joins IC-02 to IC-05. |

IC-02, IC-03 and IC-05 can proceed in parallel after IC-01; they touch separate files.

## Risks

- **pmcp stdio shutdown on EOF**: assumed to return from `run_stdio`; the process test in IC-04 proves it, and the plan falls back to racing stdin EOF if not.
- **Port 54321 in use on a developer machine**: the process tests use the fixed default port in one test function. This is a known limitation, to be revisited when the testing approach is extended (owner's note).
- **pmcp's own log records** carry no run id (not configurable); accepted by the owner (R6).
- **Template bootstrap left unfixed**: `hf-server-common::run_http` still binds `0.0.0.0` with any origin. Not reachable from the new executable; a separate ticket should fix or remove it (owner decision).

## Engineering Alignment

Confirmed from the spec and the owner's decisions: placeholder GUI hook; both transports on by default; no settings yet. Planning choices made without asking, from the docs: default port 54321 (from the owner's draft settings), loopback only (README, charter), standard-library argument rejection, no new dependency.
