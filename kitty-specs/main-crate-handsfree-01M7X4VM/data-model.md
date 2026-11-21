# Data model: Main crate handsfree

No stored data. These are the in-process types the plan introduces. Names are proposals for the tasks phase.

| Type | Fields / variants | Rules |
|---|---|---|
| `Defaults` | `http_port: u16 = 54321`, `bind: 127.0.0.1`, `start_gui: bool = true`, `serve_stdio: bool = true`, `serve_http: bool = true` | The single source of defaults (FR-009). The settings ticket replaces it. |
| `RunConfig` | `http_addr: SocketAddr`, `serve_stdio`, `serve_http`, `start_gui` | Built from `Defaults`; tests override `http_addr` with port 0 and `serve_stdio`. No file, option or environment source in this mission. |
| `RunId` | opaque hex string from pid and a nanosecond timestamp | Created once per process; carried by a root `tracing` span on handsfree's own records. |
| `GuiLauncher` (trait) | `fn start(&self) -> Result<(), GuiError>` | Called exactly once, last: after HTTP is bound and stdio is spawned. |
| `PlaceholderGui` | none | Implements `GuiLauncher`; logs "GUI not implemented yet". |

Start functions (signatures are proposals): `async fn start_mcp_http(&RunConfig) -> Result<HttpHandle, StartError>` returns after binding; `async fn start_mcp_stdio()` is spawned as a task by `main`; `fn start_gui(&dyn GuiLauncher)` is synchronous on purpose (a real GUI blocks and needs the main thread, so it must not run as a task on the runtime) and returns after the hook; `async fn start_mcp_stdio() -> Result<(), StartError>` returns when stdin closes. `HttpHandle` exposes the bound address and `stop()`.
| `StartError` | `UnknownArgument(String)`, `NotLoopback(SocketAddr)`, `HttpBind { addr, source }`, `Server(source)` | Library errors use `thiserror`; each maps to a non-zero exit and a one-line stderr message naming the cause. |

State: `Starting -> Running -> Stopping -> Exited(code)`. Transition to `Stopping` on stdio EOF, SIGINT or SIGTERM. A bind failure goes `Starting -> Exited(non-zero)` and never reaches stdio.

Invariants: the HTTP server is bound to a loopback address; nothing but MCP protocol bytes is written to standard output; every log record carries the run id.
