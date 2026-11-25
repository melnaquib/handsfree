# Implementation Plan: System tray

**Branch**: `feat/system-tray` | **Date**: 2026-11-25 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/system-tray-01M89KG5/spec.md`

Branch contract: current branch `feat/system-tray`; planning base `feat/system-tray`; final merge target `feat/system-tray`; the current branch matches the target.

## Summary

Add a tray icon to the `handsfree` crate in two layers. (1) `tray.rs`, always compiled and unit-tested in the gate: a toolkit-neutral `TrayEntry` list built from `menu_items()` and `is_enabled`, and the lookup from an entry id back to a `MenuAction`. (2) `tray_backend.rs`, compiled only with `--cfg hf_tray`: the `tray-icon` crate with its StatusNotifierItem (`ksni`) backend, which needs no GTK and no event loop on our side; menu clicks are mapped to `MenuAction`s through (1), sent over a channel, and applied by the window's existing `HandsfreeApp::apply`. When the tray cannot start, one warning is logged and the window runs as before. The cfg keeps `tray-icon` out of the gate completely (a target-cfg dependency); the way to build it is documented.

## Technical Context

**Language/Version**: Rust 1.100.0 (edition per workspace)
**Primary Dependencies**: `tray-icon` 0.26.1 with `default-features = false, features = ["ksni"]`, optional via `[target.'cfg(hf_tray)'.dependencies]`; existing eframe/egui, tracing
**Storage**: N/A
**Testing**: unit tests for the neutral glue in the gate; none for the backend (owner rule, NFR-002); manual check on a GNOME desktop with an AppIndicator extension
**Target Platform**: Linux (GNOME Wayland first); other platforms keep working without a tray (the cfg is off)
**Project Type**: single Rust workspace crate change (`crates/handsfree`)
**Constraints**: the gate (`fmt`, `clippy -D warnings`, `test --all-features`) must not build `tray-icon` or touch GTK/D-Bus/display
**Scale/Scope**: about 250 lines including tests, plus docs

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | `tray-icon` is named by the ticket (hf-kkz.1); backend feature `ksni` pulls zbus-based `ksni`, recorded in research R1 |
| Tests beside the code, no GUI tests for the tray | glue unit tests inline; backend untested by owner rule |
| Safety | the tray only sends the menu actions the window already offers; no new way to act on the desktop |
| Docs with change | help page and architecture doc updated |

## Project Structure

### Documentation (this mission)

```
kitty-specs/system-tray-01M89KG5/
├── spec.md  plan.md  research.md  tasks.md
└── checklists/requirements.md
```

### Source Code (repository root)

```
crates/handsfree/
├── Cargo.toml          # [target.'cfg(hf_tray)'.dependencies] tray-icon (ksni)
└── src/
    ├── tray.rs         # TrayEntry, tray_entries(state), action_for(id), TrayLink (channel); always compiled, unit tests
    ├── tray_backend.rs # #[cfg(hf_tray)]: start(), TrayHandle::set_state(); no tests
    ├── egui_gui.rs     # starts the tray in the eframe creation closure, passes the receiver to the app
    └── app.rs          # drains tray actions each frame, pushes the run state to the tray when it changes
Cargo.toml (workspace)  # lints: check-cfg for hf_tray
docs/                   # help, architecture, how to build with the tray
```

**Structure Decision**: one crate, two small modules; the cfg gate sits on the backend module and the dependency only.

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | Neutral glue `tray.rs`: entries from the menu model with ids and enabled flags, id to action, the channel type; unit tests | FR-001, FR-002, FR-004, FR-007, NFR-004 | gate-tested |
| IC-02 | Backend `tray_backend.rs` and its wiring (cfg, dependency, eframe closure, app drain and state push, failure fallback and logging, built-in icon) | FR-001 to FR-005, FR-006, NFR-001 to NFR-003, C-001 | cfg only |
| IC-03 | Docs and the manual check | FR-006, FR-008, SC-003 | |

## Risks

- `[target.'cfg(hf_tray)'.dependencies]` relies on Cargo evaluating custom `--cfg` flags from `RUSTFLAGS`; it does (Cargo reads `rustc --print=cfg` with the flags). The plan includes a check that a normal build does not compile `tray-icon` (`cargo tree` / `cargo build -v`).
- Workspace lint `unexpected_cfgs` must list `hf_tray` (`check-cfg`), otherwise clippy `-D warnings` fails.
- On GNOME the icon shows only with an AppIndicator/StatusNotifier extension; handled as documentation, not code.
- A repaint is needed when a tray click arrives while the window is idle: the backend closure calls `ctx.request_repaint()` through a wake callback.

## Complexity Tracking

No charter violations.
