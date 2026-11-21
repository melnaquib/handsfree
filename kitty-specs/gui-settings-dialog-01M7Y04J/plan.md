# Implementation Plan: Settings dialog

**Branch**: `feat/gui-settings-dialog` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gui-settings-dialog-*/spec.md`

Branch contract: current branch `feat/gui-settings-dialog`; planning base `feat/gui-settings-dialog`; final merge target `feat/gui-settings-dialog`; the current branch matches the target.

## Summary

Add `settings_dialog.rs`: a `SettingsDialog` holding a draft `Settings` plus text buffers for the two folders. `try_save` builds the settings, validates, and writes with `Settings::save_to`. `ui` draws all groups with labelled widgets and returns a `DialogEvent`. `HandsfreeApp` gains the settings path, a `MenuAction::Settings` item and an `egui::Window` for the dialog. `EguiGui::new(settings, path)` and `main` pass them.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: existing only (eframe/egui, egui_kittest, serde via Settings)
**Storage**: the confy settings file
**Testing**: unit tests on `try_save` with temp files; egui_kittest headless for labels
**Constraints**: no display in the gate; no secret echoed
**Scale/Scope**: about 250 lines plus tests

## Charter Check

| Rule | Status |
|---|---|
| New dependency | none |
| Safety | edits only the settings file; invalid input refused |
| Docs | help page updated |

## Project Structure

```
crates/handsfree/src/
├── settings_dialog.rs   # SettingsDialog, DialogEvent
├── menu.rs              # + MenuAction::Settings
├── app.rs               # holds settings, path, dialog window
├── egui_gui.rs          # EguiGui::new(settings, path)
└── main.rs
```

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | `SettingsDialog` state, `try_save`, `ui` | FR-002..FR-006, NFR-001, NFR-002 | temp-file tests |
| IC-02 | menu item, app window, launcher and main wiring, docs | FR-001 | kittest finds the item |

## Risks

- egui widget APIs: read the pinned source.
- Tests must never write the user's real settings file.
