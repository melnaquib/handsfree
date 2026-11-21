# Implementation Plan: GUI shell and tray menu model

**Branch**: `feat/gui-shell` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-shell-01M7XZBN/spec.md`

Branch contract: current branch `feat/gui-shell`; planning base `feat/gui-shell`; final merge target `feat/gui-shell`; the current branch matches the target.

## Summary

Add an egui window opened by the GUI hook on the main thread. `GuiLauncher::start` now returns a `GuiOutcome` (`Detached` for the placeholder, `Closed` when the user quit) so `run` can stop when the window closes. A toolkit-neutral menu model (`MenuAction`, `MenuItem`) feeds the egui menu bar and, later, the tray. A `gui.enabled` setting (default true) turns the GUI off; process tests turn it off. tray-icon is not added: it needs GTK/appindicator system libraries that are missing here.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: `eframe` (egui) and, for tests, `egui_kittest`, both rows of docs/tech-stack/README.md; verified to build here without system libraries. tray-icon NOT added (pkg-config: gobject-2.0 / gtk+-3.0 missing).
**Storage**: N/A
**Testing**: egui_kittest headless harness for the menu; unit tests for actions and outcomes; a real-window test is `#[ignore]`
**Target Platform**: Linux first; eframe is cross-platform
**Constraints**: GUI on the main thread outside tokio; a missing display is a warning; no new way to act
**Scale/Scope**: about 200 lines plus tests

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | eframe, egui_kittest are in the owner's stack table (research R1) |
| Gate headless | kittest needs no display (R2) |
| Safety | GUI only controls handsfree itself |
| Docs with change | help and README updated; tray blocker documented |

## Project Structure

```
crates/handsfree/src/
├── settings.rs     # + Gui { enabled }
├── gui.rs          # GuiOutcome, trait returns it
├── menu.rs         # MenuAction, MenuItem, menu_items()
├── app.rs          # HandsfreeApp (eframe::App), menu bar, apply()
├── egui_gui.rs     # EguiGui: GuiLauncher running eframe::run_native
├── run.rs          # Closed outcome stops the run
└── main.rs         # picks EguiGui or PlaceholderGui
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | `gui.enabled` setting, `GuiOutcome`, run stops on Closed | FR-001, FR-004, FR-005 | test with fake launchers |
| IC-02 | menu model, egui app, launcher | FR-002, FR-003, NFR-001, NFR-002 | kittest headless |
| IC-03 | main wiring, process tests with gui off, docs, tray blocker | FR-006, SC-001 | process tests use `[gui] enabled = false` |

## Risks

- eframe API names differ between versions; read the pinned source.
- A display on the developer's machine must never open a window during tests: temp settings set `gui.enabled = false`.
- tray-icon blocker: owner must install `libgtk-3-dev` and an appindicator library, or choose another gate approach.
