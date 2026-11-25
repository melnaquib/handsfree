# Architecture

Status: draft. The map of the system. Decisions and their reasons live in [adr/](adr/), the stack in [tech-stack/](tech-stack/README.md), permissions in [security/](security/README.md). This file links to them and does not repeat them.

## Shape

One local MCP server sits between an LLM client and the user's UI. The client model decides what to do; the server observes and acts, and it owns safety.

```
LLM client ──MCP (stdio / HTTP)──▶ MCP server (pmcp)
                                      │ tools (schemars schemas)
                                      ▼
                              Op engine ── control paradigms
                              (Sequence, Structured, FSM, decision tree)
                                      │
                                      ▼
                          Driver (in-process, or JSON-RPC/NDJSON)
                                      │
                    ┌─────────────────┴──────────────────┐
                    ▼                                    ▼
              Linux a11y                           other drivers
               (xa11y)                          (VT100, browser, ...)
```

A GUI and tray (egui) sit beside the server for approvals and the kill switch. They are a separate surface; the model cannot reach them. The tray has two layers: `tray.rs` (entries from the toolkit-neutral menu model, id to action, a channel; unit-tested in the gate) and `tray_backend.rs` (the `tray-icon` StatusNotifierItem backend, built only with `--cfg hf_tray`, so the quality gate never needs it). A click goes over the channel to the window app, which applies it like a window click.

## Parts

| Part | Role | Decided in |
|---|---|---|
| MCP server | Exposes a similar tool surface on every platform over stdio and/or HTTP | [tech-stack](tech-stack/README.md) |
| Op engine | Runs ops through a paradigm. A flat op list is the base; `if`/`repeat`/`call` blocks, FSMs and decision trees are paradigms behind the same seam | [ADR 0006](adr/0006-fsm-and-decision-tree-paradigms.md) |
| Expressions | CEL guards and conditions. They fail closed: any error is false | [ADR 0002](adr/0002-cel.md) |
| Enforcement path | Validation, gates, default deny and audit. Every op takes it, including ops nested in paradigms. Approval ops stay denied inside paradigms | [ADR 0006](adr/0006-fsm-and-decision-tree-paradigms.md), [security](security/permissions.md) |
| Drivers | Platform-specific observation and control. Linked in-process in v1; out-of-process drivers use JSON-RPC 2.0 over NDJSON. The server re-validates their input | [ADR 0003](adr/0003-driver-rpc.md) |
| Audit and run control | Every executed op is recorded with data minimisation, under a run id. The kill switch stops all actions | [security](security/README.md) |

## Invariants

- One enforcement path. A new paradigm or driver never bypasses it; a new paradigm needs an ADR.
- Default deny for input and screen reads. The model cannot approve its own actions or trip the kill switch.
- Visual UI first, app APIs and IPC second.
- Local only; remote access is opt-in. OS security is never bypassed: report limits instead.
- The server holds no LLM and no scheduler.

## Crates

`crates/` holds the workspace: the server binary, the shared server helpers and the core library (ops and paradigms). `hf-driver` is the shared driver machinery (ops registered by name, caps, run context); each driver crate (`hf-driver-a11y`, ...) builds on it. Paradigm and driver crates follow ADR 0006's naming as they are added.

Where no unified cross-platform library exists for a capability, a wrapper crate hides the per-platform APIs behind one trait. See [Platform APIs](tech-stack/README.md#platform-apis).

## Not yet decided

- Driver encoding beyond NDJSON ([ADR 0003](adr/0003-driver-rpc.md) is open on this).
- Input injection on Wayland (portal, libei or a crate).
- Format of tagged strings and the op vocabulary. These will be described in design docs once written.
