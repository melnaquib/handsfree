# Mission Specification: Highlight v2

**Mission Branch**: `feat/highlight-v2`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Beads ticket hf-kkz.13 "Highlight v2: zbus client, array of (rect, title, descr), egui overlay in the tray app, settings" (epic hf-kkz, GUI). Follow-up of hf-kkz.7 (GNOME extension) and hf-kkz.8 (egui overlay).

## Intent Summary

handsfree shows the person where it is about to act or what it found. v1 had two separate pieces: a GNOME Shell extension called through the `gdbus` tool with one rectangle, and an egui window that was a new process per call. v2 makes them one feature with one Rust entry point:

- One call highlights an **array of items**; each item is a rectangle with an optional **title** and an optional **description**. `Hide` clears everything.
- On GNOME the extension draws the items (labels included); a **zbus** client replaces the `gdbus` shell-out. The D-Bus method is `Show(a((iiii)ss))`: an array of `((x, y, w, h), title, descr)`, an empty string meaning none.
- Elsewhere (X11, Windows, macOS) the **egui overlay runs inside the running tray app**: one persistent, transparent, click-through viewport that draws all items. No process per call. Wayland and XWayland stay unsupported and say so.
- **Settings** (`[highlight]`) let the person change border colour, fill colour, border thickness, default duration, and (because labels are drawn) label text and background colours. Defaults come from the brand theme in `hf-brand`.

The owner approved `zbus` as a direct dependency for this mission.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Highlight several things at once, with names (Priority: P1)

A caller (the CLI today, a driver step later) passes several rectangles, some with a title and a description, and sees all of them at once.

**Acceptance Scenarios**:

1. **Given** GNOME with the extension enabled, **When** a call shows three items (one with title and description, one with title only, one bare), **Then** three borders are drawn, the labelled ones show their text, and all vanish after the duration.
2. **Given** the tray app running on X11, Windows or macOS, **When** the same call is made in-process, **Then** one click-through window draws the same three items and hides after the duration.
3. **Given** items are shown, **When** `hide` is called, **Then** all items disappear; hiding when nothing is shown is not an error.
4. **Given** items are shown, **When** a second call shows other items, **Then** the old items are replaced, not added to.

### User Story 2 - Make it look the way I like (Priority: P2)

1. **Given** the Settings dialog, **When** the person edits the highlight border colour, fill colour, thickness, default duration or label colours and saves, **Then** the next highlight uses them.
2. **Given** a settings file without a `[highlight]` section, **Then** the colours are the brand colours and the default duration and thickness are the built-in ones.
3. **Given** an invalid colour or a zero thickness or duration, **Then** load, validate and save refuse it naming the setting.

### User Story 3 - Honest failure (Priority: P1)

1. **Given** a Wayland session without the GNOME extension (or XWayland), **When** a highlight is requested, **Then** nothing is drawn and one warning per episode says why and how to fix it.
2. **Given** the extension is not installed or not enabled, **When** a highlight is requested, **Then** the call does not fail the caller, logs one warning per episode and draws nothing.
3. **Given** a request with no items, too many items, or a non-positive size, **Then** it is refused with a clear error before anything is sent.

### Edge Cases

- Empty title or description means "none" on the wire; `None` and `Some("")` are the same.
- Text longer than the limit is cut with an ellipsis; control characters are replaced with a space (the text is drawn, never interpreted).
- Negative positions are allowed (a monitor left of or above the primary).
- The egui overlay window sits at the union of the item rectangles plus a margin for labels; positions are logical points, so a scaled display needs the caller to convert (as in v1).
- A new call while a timer of an older call is pending cancels the older timer.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Highlight settings | As a user, I want a `[highlight]` settings section with border colour, fill colour, label text colour, label background colour (text `#RRGGBB` or `#RRGGBBAA`; empty means the brand default), border thickness in pixels and default duration in milliseconds, validated on load, validate and save, so that I can restyle the overlay. | High | Open |
| FR-002 | Brand defaults | As the owner, I want the default colours taken from the brand theme (`brand/themes/handsfree.toml`) through `hf-brand`, so the overlay matches the product. | High | Open |
| FR-003 | Settings dialog | As a user, I want a Highlight card in the Settings dialog to edit those values, so I need not edit the file. | Medium | Open |
| FR-004 | One item model | As a caller, I want one API that takes an array of items `{rect, optional title, optional descr}` with validation (at least one item, at most 100, positive sizes, text length limit), and a `hide` that clears all. | High | Open |
| FR-005 | D-Bus client | As a caller on GNOME, I want a `zbus` client calling `Show(a((iiii)ss))`, `SetStyle(ssiss)` and `Hide()` on `io.github.melnaquib.handsfree.Highlight`, replacing the `gdbus` runner, with a 2 second call timeout. | High | Open |
| FR-006 | GNOME extension | As a GNOME user, I want the extension to draw every item with its title and description and apply the style, on Wayland and X11. | High | Open |
| FR-007 | egui overlay in the tray | As a user of X11, Windows or macOS, I want the egui overlay to be one click-through, transparent, always-on-top viewport inside the running tray app that draws all items with labels and a deadline, instead of a process per call. | High | Open |
| FR-008 | Unsupported is reported | As a caller, I want Wayland (including XWayland), no display, and a tray that is not running reported as "unavailable" with the reason, with no window drawn in the wrong place. | High | Open |
| FR-009 | One entry point | As a caller, I want one Rust entry point (`Overlay`) that picks the backend (GNOME extension over D-Bus, else the egui overlay, else none), applies the default duration from settings when the call gives none, and never fails the caller when the overlay is missing. | High | Open |
| FR-010 | Timing | As a caller, I want items to hide by themselves after the duration (per call or default) and a newer call to cancel an older timer. | High | Open |
| FR-011 | CLI | As a user, I want `handsfree highlight X Y WIDTH HEIGHT [SECONDS] [--title TEXT] [--descr TEXT]` to still work from the command line (on GNOME), and to say where it cannot work. | Medium | Open |
| FR-012 | Dependencies | As the owner, I want `zbus` 5 as the only new D-Bus dependency (and `winit` only if needed to run the overlay thread), both already in `Cargo.lock`, with minimal features, and the `gdbus` runner removed. | High | Open |
| FR-013 | Docs | As a user, I want the GUI docs, help, doctor text, glossary-level docs and an ADR to describe the architecture, the settings, the platforms and what is untested. | Medium | Open |

### Non-Functional Requirements

| ID | Requirement | Status |
|----|----|----|
| NFR-001 | Pure logic (validation, style resolution, scene layout, wire encoding, timers, CLI parsing, settings) is covered by tests that need no display and no GNOME. The extension and the live windows are not run here (no GNOME, no display, CONTRIBUTING rule 2) and are reported as untested. | Open |
| NFR-002 | The overlay never takes input and never injects any. | Open |
| NFR-003 | A missing or failing overlay logs one warning per episode and never fails the caller. | Open |
| NFR-004 | A D-Bus call to a missing service returns within 2 seconds. | Open |

## Success Criteria

- `cargo fmt`, clippy with `-D warnings` and tests pass for hf-brand, hf-config, hf-gui and handsfree.
- The zbus client is proven against a real private D-Bus daemon in a test (skipped when `dbus-daemon` is missing).
- On a real GNOME desktop and a real X11 tray the owner sees the items (not verifiable in this session).

## Out of Scope

Wayland layer-shell, XWayland overlay, fractional scale conversion, a driver step or MCP tool that calls the overlay, per-item colours, animation, running the egui overlay from a process other than the tray, a live settings reload (settings apply on the next start, as for every setting today).

## Assumptions

- The tray app is the only process that hosts the egui overlay; a separate `handsfree highlight` process can only reach the GNOME extension.
- GNOME 45 to 48 module style for the extension, unchanged.
