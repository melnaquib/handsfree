# Implementation Plan: Help menu item

**Branch**: `feat/gui-help` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-help-01M7Y0Y4/spec.md`

Branch contract: current branch `feat/gui-help`; planning base `feat/gui-help`; final merge target `feat/gui-help`; the current branch matches the target.

## Summary

Add `help.rs`: an `Opener` trait with `SystemOpener` (the `opener` crate), `resolve_help(search_dirs, repository) -> String` and `open_help(&dyn Opener, ...)`. `MenuAction::Help` (label `Help`); the app holds a boxed opener (default system) and a status message shown on failure.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: `opener` (docs/tech-stack/README.md row 'Open files/URLs')
**Storage**: N/A
**Testing**: unit tests and egui_kittest headless; anything needing a display is `#[ignore]`
**Constraints**: no new way to act on the desktop; gate runs headless
**Scale/Scope**: small

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | opener is in the owner's stack table |
| Safety | only controls handsfree itself |
| Docs with change | help page updated |

## Project Structure

```
crates/handsfree/src/
├── help.rs   # Opener, SystemOpener, resolve_help, open_help
├── menu.rs   # + MenuAction::Help
└── app.rs    # opener, status message
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | `help.rs` resolve and open with fake opener | FR-002, FR-003, FR-004, NFR-001, NFR-002 | |
| IC-02 | menu item, app wiring, dependency, docs | FR-001 | |

## Risks

- opener API version: read the registry source.
- The user's machine may lack xdg-open; that is the failure path.
