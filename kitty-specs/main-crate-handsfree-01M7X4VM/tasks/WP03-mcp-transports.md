---
work_package_id: WP03
title: MCP over loopback HTTP and over stdio
dependencies:
- WP02
requirement_refs:
- FR-002
- FR-003
- FR-004
- FR-007
- NFR-002
planning_base_branch: feat/main-crate-handsfree
merge_target_branch: feat/main-crate-handsfree
branch_strategy: Planning artifacts for this mission were generated on feat/main-crate-handsfree. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/main-crate-handsfree unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-main-crate-handsfree-01M7X4VM
base_commit: 4f87e35e5bbdff14312c8a73d1328837d957c59b
created_at: '2026-11-21T01:15:58.206069+00:00'
subtasks:
- T012
- T013
- T014
- T015
- T016
- T017
- T018
phase: Phase 3 - Transports
agent: claude
history:
- at: '2026-11-20T20:20:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/http.rs
- crates/handsfree/src/stdio.rs
- crates/handsfree/tests/http_serve.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/http.rs
- crates/handsfree/src/stdio.rs
- crates/handsfree/tests/http_serve.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP03 – MCP over loopback HTTP and over stdio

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

`start_mcp_http` and `start_mcp_stdio` exist, each serving a fresh server built from the same function, so both expose the same tools (FR-002, FR-003, FR-004). HTTP is loopback only (NFR-002) and a busy port is an error that names the address (FR-007).

## Context & Constraints

- Depends on WP01 and WP02. Spec: FR-002, FR-003, FR-004, FR-007, NFR-001, NFR-002. Plan: IC-03 and IC-04. Research R1 (two server instances), R2 (do not reuse `hf_server_common::run_http`: it binds `0.0.0.0` with any origin).
- pmcp 2.23: `Server::run_stdio(self)` consumes the server, so stdio needs its own. HTTP uses `StreamableHttpServer::with_config_concurrent(addr, Arc<Server>, config)` and `.start().await` returning `(SocketAddr, JoinHandle)`.
- Build each server with `hf_handeye_core::build_handeye_server()`.
- Both functions are `async`. Standard output belongs to MCP in the stdio function; do not log to it.

## Subtasks

### T012 – `start_mcp_http` (test first)
1. Test first in `tests/http_serve.rs`: start with `RunConfig::default().with_http_addr("127.0.0.1:0")`, POST `{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}` over a raw `tokio::net::TcpStream` HTTP/1.1 request (headers `Content-Type: application/json`, `Accept: application/json`, `Host: 127.0.0.1`), and assert a 200 with a `result.tools` array. No HTTP client crate.
2. Implement `pub async fn start_mcp_http(cfg: &RunConfig) -> Result<HttpHandle, StartError>`: build the server, wrap in `Arc`, create `StreamableHttpServerConfig { session_id_generator: None, enable_json_response: true, allowed_origins: None, ..Default::default() }` (`None` means localhost-only origins), call `with_config_concurrent(cfg.http_addr, server, config)` then `.start().await`.

### T013 – `HttpHandle`
`HttpHandle { addr: SocketAddr, task: JoinHandle<...> }` with `addr()` and `stop(self)` that aborts the task. Test that after `stop` the port no longer accepts connections.

### T014 – Loopback guarantee (test)
`start_mcp_http` itself refuses any non-loopback address: before binding, if `!cfg.http_addr.ip().is_loopback()` return `StartError::NotLoopback(addr)`. Tests: the default config binds a loopback address; `0.0.0.0:0` and a non-loopback IPv4 address return `NotLoopback` without binding anything. This keeps the guarantee in the function, so the public `with_http_addr` test helper cannot weaken it.

### T015 – Busy port (test)
Bind a `TcpListener` on `127.0.0.1:0`, take its port, then call `start_mcp_http` with that address and assert `StartError::HttpBind { addr, .. }` whose message names the address. Map the pmcp/std bind error into `StartError` without `unwrap`.

### T016 – `start_mcp_stdio`
`pub async fn start_mcp_stdio() -> Result<(), StartError>`: build a second server and `await` `run_stdio()`; map errors to `StartError::Server`. It returns when stdin closes.

### T017 – Same tool surface (test)
Put one shared builder, `pub(crate) fn build_server() -> Result<Server, StartError>` (wrapping `hf_handeye_core::build_handeye_server()`), in `http.rs` and call it from both `start_mcp_http` and `start_mcp_stdio`. Test that two servers built from it expose the same tool names, using whichever pmcp accessor lists registered tools. If pmcp offers no public accessor, assert that both transports call `build_server()` and say so in the test's doc comment. The real comparison of the tool list returned over stdio and over HTTP is the process test in WP04 (T022).

### T018 – Module lines and gate
Add `pub mod http; pub mod stdio;` to `lib.rs` (one-line edit outside `owned_files`; note it) and run `make quality-gate`.

## Test Strategy

HTTP tests use port 0 so they never collide with port 54321 or each other. The stdio function is exercised end to end by the process tests in WP04, because pmcp's `StdioTransport` is bound to the real standard streams.

## Parallel opportunities, dependencies

Depends on WP02. WP04 depends on this package.

## Definition of Done

- HTTP serves `tools/list` on a loopback address; stop closes it.
- Busy port returns an error naming the address.
- Both transports are built from one shared builder.
- `make quality-gate` passes; no dependency added; the template run_http untouched.

## Risks and reviewer guidance

- pmcp stdio shutdown on EOF is assumed; WP04 proves it.
- Reviewer: confirm `allowed_origins` is not `any()` and the bind address is never `0.0.0.0`.

## Activity Log

- 2026-11-20T20:20:00Z – system – Prompt generated via /spec-kitty.tasks
