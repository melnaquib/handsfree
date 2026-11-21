# Implementation Plan: About dialog

**Branch**: `feat/gui-about` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-about-01M7Y0K5/spec.md`

Branch contract: current branch `feat/gui-about`; planning base `feat/gui-about`; final merge target `feat/gui-about`; the current branch matches the target.

## Summary

Add `about.rs` with `AboutInfo::current()` (from `env!` package data) and a window drawing it; add `MenuAction::About` (label `About handsfree`); the app holds an `about_open` flag and shows an `egui::Window`.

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
├── about.rs   # AboutInfo, draw
├── menu.rs    # + MenuAction::About
└── app.rs     # about window state
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | `AboutInfo` and window | FR-002, FR-003, FR-004 | |
| IC-02 | menu item, app wiring, docs | FR-001, NFR-001, NFR-002 | |

## Risks

- `env!("CARGO_PKG_REPOSITORY")` needs `repository.workspace = true` in the crate manifest.
