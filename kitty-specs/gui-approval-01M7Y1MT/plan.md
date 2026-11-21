# Implementation Plan: Approval dialog

**Branch**: `feat/gui-approval` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-approval-01M7Y1MT/spec.md`

Branch contract: current branch `feat/gui-approval`; planning base `feat/gui-approval`; final merge target `feat/gui-approval`; the current branch matches the target.

## Summary

Add `approval.rs`: `ApprovalKind`, `ApprovalRequest`, `Decision`, `channel() -> (ApprovalRequester, ApprovalInbox)`, `ApprovalTicket` and the dialog function `show`. The app polls the inbox each frame (repaint every 100 ms) and shows the first pending request; `EguiGui::with_approvals` hands the inbox to the app.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: existing only (std mpsc, eframe/egui, egui_kittest)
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
├── approval.rs   # kinds, channel, ticket, inbox, dialog
├── app.rs        # polls inbox, shows dialog
├── egui_gui.rs   # with_approvals(inbox)
└── main.rs       # creates the channel
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | approval channel, default deny | FR-001, FR-002, FR-004, FR-005, NFR-001 | |
| IC-02 | dialog, app wiring, launcher, main, docs | FR-003, FR-006, NFR-002 | |

## Risks

- `EguiGui` is no longer Clone (it owns the inbox); `start(&self)` takes it out of a mutex once.
- egui only repaints on events; the app requests a repaint every 100 ms so new requests appear.
