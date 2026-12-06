# Mission Specification: Highlight overlay

**Mission Branch**: `feat/highlight-overlay`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Beads ticket hf-kkz.8 "Highlight overlay: egui-only viewport (Windows, macOS, X11)" (epic hf-kkz, GUI).

## Intent Summary

handsfree can draw a rectangle on the screen at given coordinates, so the person sees where handsfree is about to act or what it found. The rectangle is a transparent, undecorated, always-on-top window that lets every click through. It is built only from egui/eframe viewport settings (no extra toolkit, no extra crate) and runs as its own short-lived window, like Settings and About. It is expected to work on X11, Windows and macOS. On Wayland a client cannot place a window at absolute coordinates or keep it on top, so the feature reports "unsupported" instead of drawing a window in the wrong place. Wayland layer-shell and a GNOME extension are separate tickets.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See a rectangle at screen coordinates (Priority: P1)

A caller (the CLI today, a driver step later) asks for a highlight at screen coordinates and sees a border drawn there.

**Acceptance Scenarios**:

1. **Given** an X11, Windows or macOS desktop, **When** `handsfree highlight 100 200 300 150` runs, **Then** a rectangle border appears with its top-left at (100, 200), 300 wide and 150 high, above other windows, and disappears after the duration (default 3 seconds).
2. **Given** the rectangle is shown, **When** the user clicks inside it, **Then** the click reaches the window below.
3. **Given** the rectangle is shown, **Then** it has no title bar, no taskbar or dock entry and takes no keyboard focus.

### User Story 2 - Honest failure on Wayland (Priority: P1)

On Wayland the caller is told the feature is unsupported; nothing is drawn.

**Acceptance Scenarios**:

1. **Given** a Wayland session (`XDG_SESSION_TYPE=wayland` or `WAYLAND_DISPLAY` set), **When** a highlight is requested, **Then** it fails at once with an error that says Wayland is unsupported and names the cause, and no window is created.
2. **Given** a Linux session with neither `DISPLAY` nor `WAYLAND_DISPLAY`, **Then** it fails with a "no display" error.
3. **Given** a caller that wants to know before asking, **When** it asks whether highlighting is supported, **Then** it gets the same answer without a window.

### Edge Cases

- Zero, negative, NaN or infinite sizes and coordinates, or a non-positive duration, are rejected with a clear error before any window is made.
- Positions are in logical points (egui units); on a scaled display the caller converts. Negative positions (a monitor left of or above the primary) are allowed.
- The window is a process of its own and the root window of that process: no hidden root window is needed (see research.md).

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Viewport settings | As a maintainer, I want one pure function turning a rectangle into the eframe viewport settings (position, inner size, no decorations, transparent, always on top, mouse passthrough, no taskbar entry, not resizable, not focused), so that the settings are unit-tested without a display. | High | Open |
| FR-002 | Show and end | As a user, I want `hf_gui::highlight_window(x, y, width, height, duration)` to show the rectangle border in a transparent window and close it after the duration. | High | Open |
| FR-003 | Wayland unsupported | As a user, I want a Wayland session (or no display) detected from the environment, with `highlight_window` returning an error and creating no window. | High | Open |
| FR-004 | Support query | As a caller, I want `hf_gui::highlight_supported()` to return the same verdict without opening a window. | Medium | Open |
| FR-005 | Input validation | As a caller, I want a non-finite or non-positive size or duration refused with an error before any window exists. | High | Open |
| FR-006 | CLI entry | As a user, I want `handsfree highlight X Y W H [SECONDS]` to run it from the command line, so it can be tried on a real desktop. | Medium | Open |
| FR-007 | No new dependency | As the owner, I want the feature built from the existing eframe/egui dependencies only. | High | Open |
| FR-008 | Docs | As a user, I want the GUI docs and help to say where the overlay works, that Wayland reports unsupported, and what is untested. | Medium | Open |

### Non-Functional Requirements

| ID | Requirement | Status |
|----|----|----|
| NFR-001 | Pure logic (support detection, viewport settings, validation) is covered by unit tests in the quality gate; the window itself is not tested (needs a real display, CONTRIBUTING rule 2). | Open |
| NFR-002 | The overlay adds no way to act on the desktop: it never takes input and never injects any. | Open |

## Success Criteria

- Unit tests pass for detection, settings and validation; fmt and clippy clean.
- On a real X11, Windows or macOS desktop the rectangle appears, stays on top and lets clicks through (verified by the owner; not verifiable in this session).
- On Wayland the call fails with the unsupported error.

## Out of Scope

Wayland layer-shell overlay (smithay-client-toolkit, tiny-skia), the GNOME extension, a driver step or MCP tool that shows highlights, multiple rectangles, labels, fractional-scale conversion, and any new crate.

## Assumptions

- The window is a separate short-lived process started with `handsfree highlight`, consistent with Settings and About; winit needs the main thread on macOS and Windows anyway.
