# Tasks: Main crate handsfree

Mission `main-crate-handsfree-01M7X4VM`. Branch `feat/main-crate-handsfree` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Crate skeleton and workspace member | WP01 | |
| T002 | `Defaults` single source (test first) | WP01 | |
| T003 | `StartError` | WP01 | [P] |
| T004 | `RunConfig` (test first) | WP01 | |
| T005 | GUI hook types and placeholder (test first) | WP01 | [P] |
| T006 | `start_gui`, synchronous (test first) | WP01 | |
| T007 | `lib.rs` modules and gate | WP01 | |
| T008 | `RunId` (test first) | WP02 | |
| T009 | Subscriber writing to standard error | WP02 | |
| T010 | Test: every record carries the run id | WP02 | |
| T011 | Test: nothing on standard output | WP02 | |
| T012 | `start_mcp_http` (test first) | WP03 | |
| T013 | `HttpHandle` with stop | WP03 | |
| T014 | Test: loopback only | WP03 | [P] |
| T015 | Test: busy port error | WP03 | [P] |
| T016 | `start_mcp_stdio` | WP03 | |
| T017 | Test: same tool surface | WP03 | |
| T018 | Module lines and gate | WP03 | |
| T019 | Argument rejection (test first) | WP04 | |
| T020 | Start order and shutdown logic (test first) | WP04 | |
| T021 | Plain `fn main` building the runtime | WP04 | |
| T022 | Process tests (stdout purity, exit codes, EOF) | WP04 | |
| T023 | README quick start and `docs/help` | WP04 | [P] |
| T024 | Final quality gate and quickstart run | WP04 | |
| T025 | Test: no secrets in logs | WP02 | |

## Work Packages

### WP01 – Foundation, run defaults and GUI hook (priority P1, ~260 lines)
- Goal: the crate, `Defaults`, `RunConfig`, `StartError`, and the placeholder GUI hook.
- Independent test: `cargo test -p handsfree` passes; defaults and the hook behave as specified.
- Included subtasks: T001 T002 T003 T004 T005 T006 T007
- Prompt: `tasks/WP01-foundation-and-gui-hook.md`
- Dependencies: none. Risks: library-only; the binary arrives in WP04.

### WP02 – Logging to standard error with a run id (priority P1, ~170 lines)
- Goal: all logs on standard error, every record with the run id.
- Independent test: captured records all contain the run id, including from spawned tasks.
- Included subtasks: T008 T009 T010 T011 T025
- Prompt: `tasks/WP02-logging-with-run-id.md`
- Dependencies: WP01. Risks: spans do not follow `tokio::spawn`; pmcp-internal records excluded by decision.

### WP03 – MCP over loopback HTTP and over stdio (priority P1, ~230 lines)
- Goal: `start_mcp_http` and `start_mcp_stdio`, loopback only, same tools.
- Independent test: HTTP `tools/list` on port 0; busy port error; non-loopback address refused.
- Included subtasks: T012 T013 T014 T015 T016 T017 T018
- Prompt: `tasks/WP03-mcp-transports.md`
- Dependencies: WP02. Risks: pmcp stdio shutdown on EOF is proven only in WP04.

### WP04 – Wire main, process tests and docs (priority P1, ~230 lines)
- Goal: the `handsfree` executable with the contract's start order, exit codes and docs.
- Independent test: process tests pass (including stdio vs HTTP tool lists and SIGTERM); quickstart works.
- Included subtasks: T019 T020 T021 T022 T023 T024
- Prompt: `tasks/WP04-wiring-process-and-docs.md`
- Dependencies: WP03. Risks: the blocking GUI call must stay outside the runtime.

## Dependencies and parallelism

WP01 -> WP02 -> WP03 -> WP04. The chain is sequential on purpose: WP02, WP03 and WP04 each add lines to `crates/handsfree/src/lib.rs`, and the whole mission is about 300 lines. Within a package, [P] subtasks touch different files and can be done in any order.

## MVP scope

WP01 to WP04 are all required for the ticket's acceptance criteria. WP01 alone is not a usable MVP; WP03 delivers a working server library; WP04 delivers the executable.
