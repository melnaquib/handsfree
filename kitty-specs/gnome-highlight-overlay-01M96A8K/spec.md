# Mission Specification: GNOME highlight overlay

**Mission Branch**: `feat/gnome-highlight-overlay`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Bead hf-kkz.7 "Highlight overlay: GNOME Shell extension (Wayland and X11)"

## Intent Summary

- Primary actor: the handsfree app, on behalf of a user who wants to see which screen area handsfree is about to act on.
- Trigger: a caller asks handsfree to show a highlight rectangle at screen coordinates, later asks to hide it.
- Outcome: a click-through rectangle appears above all windows and disappears on request.
- Rule: the overlay never takes input. Without the extension, handsfree keeps working and logs one clear line.
- Boundary: GNOME has no layer-shell and apps cannot raise or place windows, so a small GNOME Shell extension draws the rectangle. The extension ships inside the handsfree binary and a `doctor` command installs it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See a highlight on GNOME (Priority: P1)

A caller on a GNOME session (Wayland or X11) shows a rectangle at given coordinates and hides it again.

**Why this priority**: it is the whole point of the ticket.

**Independent Test**: from a test client on the session bus, call Show then Hide; the rectangle appears over other windows, clicks pass through it, and it disappears.

**Acceptance Scenarios**:

1. **Given** the extension is enabled, **When** Show(x, y, w, h) is called, **Then** a rectangle is drawn at that screen area above all windows.
2. **Given** the rectangle is shown, **When** the user clicks inside it, **Then** the click reaches the window below.
3. **Given** the rectangle is shown, **When** Hide is called, **Then** it disappears.

### User Story 2 - Install the extension with the doctor (Priority: P2)

A user runs `handsfree doctor` and the extension is installed and enabled.

**Why this priority**: without install, nothing shows.

**Independent Test**: run the doctor against a temporary home directory; the extension files appear in the per-user extensions directory.

**Acceptance Scenarios**:

1. **Given** the extension is not installed, **When** the user runs `handsfree doctor`, **Then** the extension files are written to the per-user GNOME Shell extensions directory and enabling is requested.
2. **Given** the extension is already installed and identical, **When** the doctor runs again, **Then** nothing changes and the doctor says so.
3. **Given** a Wayland session, **When** the doctor finishes, **Then** it tells the user to log out and in once.

### User Story 3 - Work without the extension (Priority: P2)

**Acceptance Scenarios**:

1. **Given** the extension is missing or not enabled, **When** a highlight is requested, **Then** no overlay is drawn, the request returns without failing the caller's run, and one clear log line names the cause and the fix.

### Edge Cases

- Zero or negative width or height: rejected before any call.
- The desktop is not GNOME, or no session bus: same as a missing extension.
- The extension is disabled mid-run: Show and Hide fall back to the missing-extension path.
- Hide when nothing is shown: succeeds.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Overlay draws | As a user, I want a highlight rectangle above all windows so that I see the target area. | High | Open |
| FR-002 | Click-through | As a user, I want the rectangle to pass clicks through so that it never blocks my work. | High | Open |
| FR-003 | Bus interface | As a caller, I want a session-bus interface `io.github.melnaquib.handsfree.Highlight` with `Show(x, y, w, h)` and `Hide` so that I can drive the overlay. | High | Open |
| FR-004 | Client | As handsfree, I want a client that calls Show and Hide and validates the rectangle so that bad input never reaches the bus. | High | Open |
| FR-005 | Embedded files | As a user, I want the extension files embedded in the binary so that one executable is all I install. | High | Open |
| FR-006 | Doctor install | As a user, I want `handsfree doctor` to install and enable the extension so that I need no manual steps. | High | Open |
| FR-007 | Graceful absence | As a user, I want no overlay and one clear log line when the extension is missing so that handsfree still works. | High | Open |
| FR-008 | Docs | As a user, I want help and developer docs for the overlay and the doctor so that I can set it up. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Call latency | A Show or Hide call returns in under 500 ms when the bus answers, and gives up within 2 s when it does not. | Performance | Medium | Open |
| NFR-002 | Repeatable doctor | Running the doctor twice leaves the same files and reports no change the second time. | Reliability | Medium | Open |
| NFR-003 | No screen data | The overlay carries only four integers; nothing about screen content is logged. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | No new crate | No dependency or workspace crate is added without owner approval. | Business | High | Open |
| C-002 | GNOME 45+ | The extension uses the GNOME 45 module style and targets GNOME 45 to 48. | Technical | High | Open |
| C-003 | Untestable here | The real overlay cannot be run in the build environment; unit tests cover everything else and the rest is stated as untested. | Technical | Medium | Open |

### Key Entities

- Highlight rectangle: x, y, width, height in screen pixels.
- Extension: the GNOME Shell extension (metadata and code) embedded in the binary.

## Assumptions

- The bead names zbus; it is not an approved dependency, so the first version calls the bus through the `gdbus` tool from GLib behind a small trait. Swapping in zbus later changes one type.
- The doctor did not exist; the smallest version is one `doctor` subcommand that handles this extension only.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- SC-001: Show and Hide from a test client work on Ubuntu GNOME Wayland (to be confirmed by the owner on a real desktop).
- SC-002: Running the doctor on a clean home directory installs the extension in one run, and a second run reports no change.
- SC-003: With the extension missing, 100% of highlight requests return without error and log exactly one line per missing-extension episode.
