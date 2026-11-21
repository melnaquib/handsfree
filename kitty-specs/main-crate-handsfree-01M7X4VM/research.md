# Research: Main crate handsfree

Findings from reading the existing workspace and the pinned `pmcp` 2.23.0 source. Each finding has a decision.

## R1. One server value cannot serve both transports

- Finding: `Server::run_stdio(self)` consumes the server. `StreamableHttpServer::with_config_concurrent(addr, Arc<Server>, config)` takes a shared one.
- Decision: build the server twice from the same builder function (`hf_handeye_core::build_handeye_server()`), one for stdio, one for HTTP. Both therefore expose the same tool surface (FR-004, SC-001). The tools are stateless in the current template.
- Rejected: sharing one `Arc<Server>`; `run_stdio` cannot take it.

## R2. The template HTTP bootstrap must not be reused as is

- Finding: `hf_server_common::run_http` binds `0.0.0.0`, sets `AllowedOrigins::any()`, reads `PORT` / `MCP_HTTP_PORT` and auth variables from the environment, and starts a 60 s health-check loop. It also calls `init_logging()`, whose default `fmt` layer writes to standard output.
- Consequence: it breaks NFR-001 (clean stdio stream), NFR-002 (local by default) and C-005 (no environment settings). The user said to leave the template alone.
- Decision: the new crate starts `StreamableHttpServer` itself, bound to `127.0.0.1`, with `AllowedOrigins::localhost()` (the library default when `None`), no auth middleware, and logging to standard error. `hf-handeye-server` and `hf-server-common` stay untouched. Follow-up for the owner: fix or remove the template bootstrap in a separate ticket.

## R3. Default port

- Finding: the README quick start suggests 3000; the owner's draft settings use `54321`.
- Decision: default HTTP port 54321, defined once in `Defaults` (FR-009). 3000 collides with common dev servers.

## R4. Startup order

- Decision: bind HTTP first (awaited), then spawn stdio as a task, then call the GUI hook last. A busy port fails before stdio starts, so stdio is never left running (spec scenario 2 of story 2). The GUI goes last because a real GUI blocks the main thread until its window closes.
- Shutdown: stdio EOF, SIGINT or SIGTERM ends the process; the HTTP task is stopped and the GUI hook's handle dropped (FR-008).

## R4b. Shape of `main`

- Decision (owner): a plain `fn main` that builds the tokio runtime itself (`Runtime::new()`), not `#[tokio::main]`. The main thread then stays free for a real GUI's event loop. HTTP and stdio run on the runtime; `start_gui` is called from the main thread, outside the runtime. No new dependency.

## R5. Argument handling

- Finding: `clap` is in the tech stack but not yet a workspace dependency. This mission accepts no options.
- Decision: reject any argument with the standard library and print a one-line message. No new dependency. `clap` arrives with the settings ticket (hf-coy.2).

## R6. Run id in log records

- Finding: NFR-003 needs a run id on records. No uuid or ulid crate is a dependency. Spans do not follow tasks that pmcp spawns internally, and pmcp's own logging is not configurable.
- Decision (owner): leave pmcp's own log records alone. The run id covers every record handsfree's own code writes. Generate the id from the process id and a nanosecond timestamp, hex encoded, no new dependency. Attach it as a field of a root `tracing` span, instrument the tasks handsfree spawns with it, and set `with_current_span(true)` so records carry it. A test captures log output from handsfree code, including a spawned instrumented task, and checks every line has the field. Records from pmcp internals may lack it; the README states this.
- Secrets: handsfree logs only the run id, addresses, ports and error text. A test sets a sentinel secret in the environment and asserts it never appears in captured logs.

## R7. GUI hook

- Finding: the GUI epic (hf-kkz) is separate and egui/eframe are not dependencies.
- Decision (owner): a placeholder. A `GuiLauncher` trait with `start(&self)`; `PlaceholderGui` logs that the GUI is not implemented and returns. A start failure is logged as a warning and does not stop MCP (assumption in the spec).

## R8. Supply chain

- No dependency is added or upgraded in this mission (tokio, pmcp, tracing, tracing-subscriber, thiserror and anyhow are existing workspace dependencies). The supply-chain and adversarial-squad steps do not apply.

## Charter and ADR check

- Charter: safe by default (loopback only, no new way to act), no `unwrap`/`expect`, tests first, quality gate. No conflict.
- ADR 0003 (driver RPC) and ADR 0006 (paradigms) are not touched.
