# Implementation Plan: Highlight v2

**Branch**: `feat/highlight-v2` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/highlight-v2-01M96DJ6/spec.md`

Branch contract: current branch `feat/highlight-v2`; planning base `feat/highlight-v2`; final merge target `feat/highlight-v2`; the current branch matches the target.

## Summary

Three layers, three work packages, in a chain:

1. **Settings and brand** (`hf-brand`, `hf-config`, Settings dialog): the `[highlight]` section, colour parsing, brand defaults, and one resolved `HighlightStyle` that both backends receive.
2. **egui overlay in the tray** (`hf-gui`): replace the process-per-call window by one persistent, hidden-until-needed, click-through viewport on its own thread inside the tray process; global `highlight_show` / `highlight_hide`.
3. **Entry point, D-Bus client, extension, CLI, docs** (`handsfree`): `Overlay` picks the backend; `ZbusHighlighter` replaces `GdbusHighlighter`; the extension draws items and labels; CLI; docs and ADR.

## Technical Context

**Language/Version**: Rust per `rust-toolchain.toml`
**Primary Dependencies**: `zbus` 5 (approved; the lock holds 5.19.0; `default-features = false, features = ["async-io", "blocking-api"]`, identical to the features already compiled for atspi and egui); `winit` 0.30 (already in the lock via eframe, `default-features = false, features = ["x11"]`, needed only for `EventLoopBuilderExtX11::with_any_thread` so the overlay's event loop can run off the main thread, which the GTK tray occupies); `hf-brand` becomes a dependency of `hf-config` (path crate). No other crate.
**Storage**: settings file (confy), new `[highlight]` table
**Testing**: unit tests everywhere; zbus client tested against a private `dbus-daemon` started by the test (skipped when the binary is missing); no window and no GNOME needed
**Target Platform**: GNOME (extension, Wayland and X11); X11, Windows, macOS (egui, tray only; the tray is Linux only today); Wayland/XWayland unsupported
**Constraints**: edits to shared files minimal: root `Cargo.toml` (two workspace lines), `settings_dialog.rs` (one card), docs tables

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | zbus approved by the owner; `winit` is a direct reference to a crate already in the lock, flagged in the report as a decision |
| GUI principles | plain functions, brand from `hf-brand`, one file per window; the overlay draws with painter calls and the resolved style, no hard-coded colours (defaults are the brand theme) |
| Done means run | cannot be run here (no GNOME, no display); stated in the report and docs |
| Safe by default | the overlay takes no input and injects none; text is drawn, never interpreted |
| Docs with change | gui.md, help page, ADR 0008, glossary line, extension metadata |

## Design

### Wire contract (D-Bus, session bus, name and path unchanged)

- `Show(a((iiii)ss))`: array of `((x, y, w, h), title, descr)`; empty string means none; replaces what is shown.
- `Hide()`: clears all.
- `SetStyle(ssiss)`: border, fill, thickness (pixels), label text, label background; colours as CSS `rgba(r, g, b, a)` strings. Called by the client before each `Show` (cheap and robust to an extension restart). The owner fixed only `Show`; styling needs a second method because the settings live on the client side.
- The extension owns no timers; the client calls `Hide` after the duration.

### Settings (`hf-config`)

`[highlight]`: `border_color`, `fill_color`, `label_text_color`, `label_background_color` (String; "" = brand default), `border_thickness` (u32 pixels, default 3, 1..=32), `default_duration_ms` (u64, default 3000, 1..=600000). `parse_color("#RRGGBB" | "#RRGGBBAA") -> Option<[u8; 4]>`. `Highlight::style() -> HighlightStyle` resolves each colour (empty or unparsable falls back to the brand default; validation already rejects unparsable). `deny_unknown_fields` as everywhere.

### Brand (`hf-brand`)

Embeds `brand/themes/handsfree.toml`; `highlight_defaults() -> HighlightColors { border, fill, label_text, label_background }` from `colors.primary` (border; fill is the same colour at alpha 0x30; label background the same at alpha 0xF2) and `colors.dark.on_primary` (label text). A test parses the file.

### hf-gui overlay

- Types: `OverlayItem { x, y, w, h: i32, title: String, descr: String }` (empty string = none).
- Pure functions (tested): `scene_bounds(items, thickness) -> WindowRect` (union of items inflated by `thickness + PAD`, plus `LABEL_ROOM` of 72 points above for labels), `label_anchor(item, bounds)`, `clamp_text(text) -> String`, `to_color32([u8;4])`, `viewport_builder()` (hidden, transparent, no decorations, always on top, mouse passthrough, no taskbar, not resizable, inactive), `session_support` (kept; Wayland/XWayland/no display refused).
- State: a process-global `OnceLock<Overlay>` holding `Mutex<Option<Scene>>` and the `egui::Context` once the window exists. `start_overlay()` (called by the tray after `gtk::init`) checks `highlight_supported()`, then spawns a thread running `eframe::run_native` with `event_loop_builder = with_any_thread(true)` (Linux). `highlight_show(items, style, duration)` validates, stores the scene with a deadline and wakes the app; `highlight_hide()` clears it. Before `start_overlay` (or on failure) both return `Err(GuiError)` naming the reason.
- App: each frame reads the scene; when it changed it sends `OuterPosition`, `InnerSize`, `Visible(true)`; draws each item as fill plus border plus label (title in strong text, description below, on the label background, above the item, below if there is no room above); at the deadline or on hide it sends `Visible(false)` and keeps a slow repaint timer so the loop stays alive (a winit event loop cannot be created twice in a process).
- The tray adds a "Highlight test" entry drawing a demo item with the saved style, so the owner can try it on a real X11 desktop.
- `highlight_window` (process per call) and the CLI path to it are removed.

### handsfree

- `Rect`, `Item { rect, title: Option<String>, descr: Option<String> }`, `HighlightError` (EmptyRect, NoItems, TooManyItems, Unavailable).
- `Highlighter` trait: `show(&self, items: &[Item], style: &HighlightStyle, duration: Duration)`, `hide()`.
- `ZbusHighlighter`: lazily opens `zbus::blocking::Connection::session()` with `method_timeout(2 s)`; `with_connection(conn, destination)` for tests; encodes `Show` as `Vec<((i32, i32, i32, i32), String, String)>`; spawns a timer thread (generation counter) that calls `Hide`.
- `EguiHighlighter` (feature `gui`): forwards to `hf_gui::highlight_show` / `highlight_hide` (the overlay owns its deadline).
- `NoHighlight`, `Overlay` (warn once per episode; default duration from settings; `detect(current_desktop, settings)`: GNOME then zbus, else egui when the gui feature is on and the session is supported, else none with the reason).
- CLI `Command::Highlight { x, y, width, height, seconds, title, descr }`: runs through `Overlay`, sleeps for the duration, hides. Works on GNOME; elsewhere reports that the egui overlay lives in the tray app.
- `extension.js`: pool of widgets (border and fill), one label box per labelled item, `SetStyle`; `metadata.json` text.
- `doctor.rs` unchanged apart from tests that reference the extension text if any; `CommandRunner` stays (doctor uses it).

## Project Structure

```
Cargo.toml                                   (zbus, winit workspace lines)        WP01
crates/hf-brand/src/lib.rs (+ tests)                                              WP01
crates/hf-config/src/lib.rs, Cargo.toml                                           WP01
crates/hf-gui/src/settings_dialog.rs (+tests)                                     WP01
crates/hf-gui/src/highlight.rs, highlight_tests.rs, lib.rs, systray.rs, Cargo.toml WP02
crates/handsfree/src/highlight.rs, highlight_tests.rs, config.rs, main.rs,
  crates/handsfree/extension/*, Cargo.toml, doctor.rs (if needed)                  WP03
docs/tech-stack/gui.md, docs/adr/0008-*.md, docs/adr/README.md, help/README.md,
  docs/glossary.md?                                                                WP03
```

## Risks

- The extension, the live egui window, the tray entry and the hidden-window repaint behaviour on X11 are unverified here (no GNOME, no display).
- A hidden winit window may not receive redraw requests on some X11 setups; mitigated by never destroying the window and a slow timer, but only a real run can confirm.
- `zbus` blocking calls from inside a tokio worker block that worker for up to the timeout; callers on async paths should use `spawn_blocking` (documented).
- Compositor needed for transparency on X11.

## Amendment 2026-12-06: threading changed to design B

At the coordinator's request after acceptance, the thread layout was reversed: egui/eframe runs on the main thread and GTK (tray) runs on a spawned thread, as in the `tray-icon` egui example. The direct `winit` dependency and `with_any_thread` are dropped (this supersedes the `winit` lines above and decision `plan.overlay-thread`). Tray entries reach the main thread through a channel and `ctx.request_repaint()`; the 250 ms idle poll is gone; a panic or failure of the tray thread is reported through a message. Details: `mainloop.rs`, ADR 0008.
