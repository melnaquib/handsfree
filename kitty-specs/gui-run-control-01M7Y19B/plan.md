# Implementation Plan: Record, pause and stop menu section

**Branch**: `feat/gui-run-control` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-run-control-01M7Y19B/spec.md`

Branch contract: current branch `feat/gui-run-control`; planning base `feat/gui-run-control`; final merge target `feat/gui-run-control`; the current branch matches the target.

## Summary

Add `run_control.rs`: `RunState`, `transition(state, action) -> Option<RunState>`, `trait RunControl` and `PlaceholderControl`. Extend the menu model with `Record`, `Pause`, `Stop` and `is_enabled(action, state)`; the app holds the state and a boxed control and applies transitions.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: existing only (eframe/egui, egui_kittest)
**Storage**: N/A
**Testing**: unit tests and egui_kittest headless; anything needing a display is `#[ignore]`
**Constraints**: no new way to act on the desktop; gate runs headless
**Scale/Scope**: small

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none added |
| Safety | only controls handsfree itself |
| Docs with change | help page updated |

## Project Structure

```
crates/handsfree/src/
├── run_control.rs   # RunState, transition, RunControl, PlaceholderControl
├── menu.rs          # + Record, Pause, Stop, is_enabled
└── app.rs           # state, control, enabled menu items
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | state machine and control trait | FR-002, FR-004 | |
| IC-02 | menu items, enabled states, app wiring, docs | FR-001, FR-003, FR-005, NFR-001, NFR-002 | |

## Risks

- Menu items now carry enabled state; the egui menu must use `add_enabled`.
