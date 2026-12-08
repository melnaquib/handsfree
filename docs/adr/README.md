# Architecture decision records

Format: `NNNN-short-title.md`, copied from [0000-template.md](0000-template.md).

## Index
| ID | Title | Status | Supersedes |
|---|---|---|---|
| [0002](0002-cel.md) | CEL expressions | accepted (library: `cel` 0.15.0) | - |
| [0003](0003-driver-rpc.md) | Driver RPC (JSON-RPC 2.0) | accepted for protocol; encoding open | - |
| [0006](0006-fsm-and-decision-tree-paradigms.md) | FSM and decision tree are control paradigms in their own crates | accepted | - |
| [0007](0007-drivers-as-in-process-mcp-servers.md) | Drivers are in-process MCP servers registered at link time | accepted | - |
| [0008](0008-highlight-overlay.md) | Highlight overlay: one API, an extension over D-Bus and an egui window in the tray | accepted | - |
| [0009](0009-the-model-sends-the-whole-plan-at-once.md) | The model sends the whole plan at once; the server coordinates and does not bend to a client | accepted | - |

## Rules
- Never edit an accepted ADR's decision. Write a new ADR that supersedes it.
- Charter changes that come from a decision cite the ADR.
