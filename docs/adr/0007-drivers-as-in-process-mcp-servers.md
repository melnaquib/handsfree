# 0007. Drivers are in-process MCP servers registered at link time

* Status: accepted
* Date: 2026-12-04
* Deciders: Mustafa

## Context and Problem Statement

Each driver exposes its steps as MCP tools. Three things had to be decided:

1. How a driver's steps become pmcp tools.
2. How the server finds the drivers that are linked in.
3. Where per-call driver work (the coordination middleware) is installed.

pmcp 2.23 limits the choices: `#[mcp_tool]` takes at most one args parameter, a `&self` tool needs `#[mcp_server]` on its impl block, only one `McpServer` impl is generated per type, and a `ToolMiddleware` can only be added on the `ServerBuilder` before `build()`.

## Considered Candidates

1. **inventory** (registration through a constructor that runs at load)
   * Pros: simple.
   * Cons: runs code before `main`.
2. **typetag** (trait objects through serde)
   * Pros: serde-based.
   * Cons: solves serialising trait objects, not finding drivers.
3. **linkme** (distributed slices)
   * Pros: no code runs before `main`; a plain `static` list.
   * Cons: the driver crate must be linked (`use hf_driver_a11y as _;`).

## Decision Outcome

Chosen option: "linkme", because nothing runs before `main`.

- A driver is one `#[driver(prefix = "...")]` impl block in one file. `#[driver]` runs the step chain (`step_coord`, `step_doc`, `mcp_tool`) on each tagged method and emits `#[mcp_server]`. Tool names are `<prefix>_<fn>`.
- Each step takes `<Step>StepInput` and returns `<Step>StepOutput`. `run_cxt` is an optional last field of every input, so it is in the schema and pmcp validates it.
- A driver registers a `DriverEntry` in the `DRIVERS` slice. `build_handeye_server` loops over it: `init()`, collect the driver's `coord_hooks()`, then `register()`. One `CoordMiddleware` for all the drivers is installed with `tool_middleware` at the end.
- `CoordMiddleware` serves all the drivers. It reads `run_cxt` from the call arguments as JSON and finds the driver by `run_cxt.driver_id`; a call with no `run_cxt` or an unknown driver goes through untouched. For a known driver it awaits `step_turn` before the step runs and then replaces the arguments with its own `eval_overrides` (empty for now: it will call helper functions that evaluate `run_cxt.args_overrides`), reporting progress in between. It does not deserialize or check `run_cxt`.

## Consequences

* Pros: no load-time code; one schema for the tool, the input struct and the docs; the middleware is tested through a real server.
* Cons: one `#[mcp_server]` block per driver type, so a driver cannot split its steps across files; tool names of two drivers can collide (no prefix check yet); every registered step is exposed, with no approval layer yet.

## Confirmation

`crates/hf-driver-a11y/tests/tools.rs` and `middleware_via_server.rs`. Revisit when pmcp allows several `McpServer` impls per type or a server-level tool prefix (see the parked pmcp issues).
