# Implementation Plan: GNOME highlight overlay

**Branch**: `feat/gnome-highlight-overlay` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/gnome-highlight-overlay-01M96A8K/spec.md`

## Summary

GNOME's Mutter has no layer-shell, so the overlay is a GNOME Shell extension (GJS, GNOME 45 module style). It draws a non-reactive `St.Widget` on `Main.layoutManager.addTopChrome(widget, {affectsInputRegion: false})` and exports `io.github.melnaquib.handsfree.Highlight` (`Show(iiii)`, `Hide()`) on the session bus. The handsfree binary embeds the extension files with `include_str!` and a new `handsfree doctor` subcommand installs and enables them. The client side is a `Highlighter` trait with a `GdbusHighlighter` (calls the `gdbus` tool) and a `NoHighlight` fallback.

## Technical Context

**Language/Version**: Rust 1.100 (workspace), GJS (GNOME 45 to 48) for the extension
**Primary Dependencies**: none new. zbus is not approved (CONTRIBUTING rule 8), so the client runs `gdbus call` (GLib, present on every GNOME desktop) through `std::process::Command`. Swapping to zbus later replaces one type behind the trait.
**Storage**: files under `$XDG_DATA_HOME/gnome-shell/extensions/<uuid>/` (default `~/.local/share/...`)
**Testing**: `cargo test -p handsfree`: rectangle validation, gdbus argument building, the once-per-episode log, the introspection XML constant matching the JS (string checks), doctor install in a temp dir with a fake `gnome-extensions` runner, argument parsing. Not testable here: the GJS code running in a real GNOME Shell, click-through, stacking.
**Target Platform**: Ubuntu GNOME (Wayland and X11). Other desktops get `NoHighlight`.
**Project Type**: Rust workspace, existing crate `handsfree`
**Constraints**: no new crate, `unwrap`/`expect` denied, every public item documented.

## Charter / Governance Check

No charter file exists for this project; CONTRIBUTING rules apply (TDD, no new deps, docs, tracing not println in library code). The doctor prints to stdout in the binary path only (a plain `fn` returning a report, printed by `main`).

## Design

### Files

| Path | Role |
|---|---|
| `crates/handsfree/extension/metadata.json` | uuid `handsfree-highlight@melnaquib.github.io`, shell-version 45 to 48 |
| `crates/handsfree/extension/extension.js` | GJS: widget, D-Bus export, enable/disable |
| `crates/handsfree/src/highlight.rs` | `Rect`, bus constants, `Highlighter`, `GdbusHighlighter`, `NoHighlight`, `detect()` |
| `crates/handsfree/src/doctor.rs` | `install_extension`, `Runner` trait, report |
| `crates/handsfree/src/config.rs` | `Command::Doctor`, `parse_args` |
| `crates/handsfree/src/main.rs` | run the doctor |
| `help/README.md`, `docs/tech-stack/gui.md`, `docs/README.md` | docs (minimal) |

### Behavior

- `Rect::new(x, y, w, h)` rejects `w <= 0` or `h <= 0` (`HighlightError::EmptyRect`).
- `GdbusHighlighter::show` runs `gdbus call --session --timeout 2 --dest io.github.melnaquib.handsfree.Highlight --object-path /io/github/melnaquib/handsfree/Highlight --method io.github.melnaquib.handsfree.Highlight.Show x y w h`. A command runner trait lets tests record arguments.
- A failed call (gdbus missing, name not owned) returns `HighlightError::Unavailable`; the wrapper `Overlay` logs one `warn!` per episode ("highlight overlay unavailable: ... run `handsfree doctor`") and swallows the error; the next success resets the episode.
- `doctor`: writes `metadata.json` and `extension.js` only when content differs; runs `gnome-extensions enable <uuid>` through the runner; reports `Installed`/`Unchanged`, whether enabling worked, and a log-out note when `XDG_SESSION_TYPE=wayland`.

### Not done / owner decisions

- zbus client (needs approval).
- A real GNOME session test.
- Wiring a MCP `highlight` step (the driver step "Highlight" is a later bead).

## Work packages

One work package (WP01): extension files, `highlight` module, `doctor` module, `handsfree doctor` argument, docs. The ticket is small and the pieces share the embedded files; a split would only add lane overhead.
