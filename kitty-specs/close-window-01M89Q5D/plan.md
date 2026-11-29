# Implementation Plan: Close a window

**Branch**: `feat/close-window` | **Date**: 2026-11-25 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/close-window-01M89Q5D/spec.md`

Branch contract: current branch `feat/close-window`; planning base `feat/close-window`; final merge target `feat/close-window`; the current branch matches the target.

## Summary

Add `ActionKind::CloseWindow` and `Action::CloseWindow { window: WindowId }` to `hf-driver-a11y`, performed in `acting.rs` (validate the window id, policy, approval text naming the window, audit, as for every action) and exposed as the act step `close_window` in `steps.rs`. `perform` looks for the window's Close button (first descendant in tree order with role button and name `Close`, found by a selector search rooted at the window) and presses it through its accessibility action; if there is none it calls `Element::close()`; an `Unsupported` from that becomes a clear refusal. The result is dispatched with `Verified::Unverifiable` and a reason naming the method and that the window may stay open.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: existing only (xa11y 0.16.1)
**Storage**: N/A
**Testing**: xa11y mock provider and the overlay in `tests/common/mod.rs` (extended with a synthetic Close button under "Second Window" so the button path can be tested); the per-step enforcement matrix gets a `close_window` case
**Target Platform**: Linux first (GNOME Wayland: button path; X11: fallback)
**Constraints**: no new dependency; gate headless

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none |
| Safety | default policy asks; approval text names the window; one enforcement path |
| Docs with change | `docs/drivers/a11y/README.md` updated |

## Project Structure

```
crates/hf-driver-a11y/
├── src/action.rs   # + ActionKind::CloseWindow, Action::CloseWindow (ALL becomes 11)
├── src/acting.rs   # validate (window id), describe, perform (button, then Element::close), target_of
├── src/steps.rs      # close_window step
├── src/error.rs    # if a new ActionError variant is needed (Unsupported already exists)
├── tests/actions.rs, tests/steps.rs, tests/common/mod.rs
docs/drivers/a11y/README.md
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | Action kind and variant, approval text, audit target | FR-001, FR-004 | exhaustive matches in action.rs, acting.rs, approval_ops.rs |
| IC-02 | Perform: Close button search then `Element::close()` | FR-002, FR-003, FR-005, NFR-003 | |
| IC-03 | Step, enforcement matrix case, tests, docs | FR-001, FR-006, NFR-001, NFR-002 | |

## Risks

- Adding an `ActionKind` touches exhaustive matches (bridge in `crates/handsfree/src/approval_bridge.rs` has a `_` arm: check it still routes the new kind to the approval dialog).
- The button name `Close` is English only; documented limit.

## Complexity Tracking

No charter violations.
