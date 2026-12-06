# Implementation Plan: Highlight overlay

**Branch**: `feat/highlight-overlay` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/highlight-overlay-01M96A92/spec.md`

Branch contract: current branch `feat/highlight-overlay`; planning base `feat/highlight-overlay`; final merge target `feat/highlight-overlay`; the current branch matches the target.

## Summary

Add `crates/hf-gui/src/highlight.rs` (tests in `highlight_tests.rs`): pure functions for the session verdict (`session_support`), input validation and the `egui::ViewportBuilder` (`viewport_builder`), plus the public `highlight_supported()` and `highlight_window(x, y, width, height, duration)` (plain numbers, so `handsfree` needs no egui type). The window is the root window of a short-lived process: an `eframe::App` with a transparent clear colour that paints a 4 px border and closes itself after the duration. `handsfree highlight X Y W H [SECONDS]` runs it. No new crate; the spike (research.md) found no reason for a hidden root.

## Technical Context

**Language/Version**: Rust per `rust-toolchain.toml`
**Primary Dependencies**: existing `eframe`/`egui` 0.37, `thiserror`, `tracing`; none added
**Storage**: N/A
**Testing**: unit tests for verdict, validation, builder fields; no window test (needs a display; CONTRIBUTING rule 2)
**Target Platform**: X11, Windows, macOS; Wayland reports unsupported
**Project Type**: workspace crates `hf-gui` (feature) and `handsfree` (CLI wiring)
**Constraints**: no new dependency; edits to shared files kept minimal
**Scale/Scope**: about 150 lines of code, 120 of tests, docs

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none added (FR-007) |
| GUI principles: library first, plain functions, one file per window | plain functions over `egui::ViewportBuilder` and `egui::Rect`; one file `highlight.rs`; no wrapper types, no traits |
| Done means run | cannot be run in this session (no display); stated plainly in the report and docs |
| Safe by default | the overlay takes no input and injects none |
| Docs with change | `docs/tech-stack/gui.md` platform note, `help/` page line |

## Design

- `session_support(linux: bool, env: impl Fn(&str) -> Option<String>) -> Result<(), String>`: pure. Non-Linux: Ok. Linux: Err("Wayland ...") if `XDG_SESSION_TYPE == wayland` or `WAYLAND_DISPLAY` non-empty; Err("no display") if `DISPLAY` empty; else Ok.
- `highlight_supported() -> Result<(), GuiError>`: `session_support(cfg!(target_os = "linux"), std::env::var().ok())`.
- `check(rect, duration) -> Result<(), GuiError>`: finite coordinates, finite positive size, positive finite duration.
- `viewport_builder(rect) -> egui::ViewportBuilder`: title, position, inner size, decorations off, transparent, always on top, mouse passthrough, taskbar off, not resizable, not active.
- `HighlightApp { deadline }`: `clear_color` transparent; `ui` paints `rect_stroke` inset by half the stroke, requests a repaint at the deadline, sends `Close` after it.
- `highlight_window`: support check, then input check, then `eframe::run_native` with `viewport_builder`.
- CLI: `Command::Highlight { x, y, width, height, seconds }` (Copy, f32 fields; `Eq` dropped from its derive), parsed by `parse_args` from four numbers and an optional duration; `main.rs` calls `hf_gui::highlight_window`. A usage error names the missing argument.

## Project Structure

```
crates/hf-gui/src/highlight.rs, highlight_tests.rs   (new)
crates/hf-gui/src/lib.rs                              (mod + pub use)
crates/handsfree/src/config.rs, main.rs               (Command::Highlight, parse, run)
docs/tech-stack/gui.md, docs/README.md?, help/README.md
```

## Risks

- Real-display behaviour is unverified (research R5); the owner must run `handsfree highlight 100 100 300 200` on X11, Windows and macOS.
- Tiling X11 window managers may ignore position hints.
- Transparency on X11 needs a compositor.
