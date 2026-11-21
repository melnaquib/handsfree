# Process contract: `handsfree`

## Invocation
`handsfree` takes no arguments. Any argument is refused: exit code 2, one line on standard error naming the argument.

## Transports
| Transport | Where | Notes |
|---|---|---|
| stdio | the process's standard input and output | MCP JSON-RPC, one message per line. Standard output carries protocol bytes only. |
| HTTP | `http://127.0.0.1:54321/` | MCP streamable HTTP via pmcp. Loopback only. Origins limited to localhost. |

Both expose the same tools.

## Standard streams
- Standard output: MCP protocol messages only (NFR-001).
- Standard error: all logs. Every record has a run id field (NFR-003).

## Exit codes
| Code | Meaning |
|---|---|
| 0 | Clean stop: stdio closed, or SIGINT/SIGTERM |
| 1 | Runtime failure, for example the HTTP port is already in use (message names the address) |
| 2 | Unknown argument |

## Lifecycle
1. Parse arguments (none allowed).
2. Initialise logging to standard error with the run id.
3. Bind HTTP. On failure exit 1.
4. Start serving stdio as a background task.
5. Call the GUI hook once, last. A failure logs a warning and continues. A real GUI would block here until its window closes.
6. Wait for stdio EOF, a stop signal or an error, then stop the HTTP task and exit.
