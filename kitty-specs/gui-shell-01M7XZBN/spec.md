# Mission Specification: GUI shell and tray menu model

**Mission Branch**: `feat/gui-shell`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.1 "System tray" (epic hf-kkz, GUI).

## Intent Summary

handsfree gets a desktop GUI entry point. When the GUI is enabled, the GUI hook opens a small egui window on the main thread with a menu, while MCP keeps running on the runtime. The menu is described by a toolkit-neutral model so the system tray (tray-icon) can mirror the same items later. The tray icon itself is not delivered here: tray-icon needs GTK and appindicator development libraries that the build machine does not have; it stays on ticket hf-kkz.1 as a documented blocker. Primary actor: the person running handsfree on a desktop. Trigger: launch with `gui.enabled` true (default). Outcome: a window with a menu; Quit stops handsfree. Rule that always holds: a GUI that cannot start (no display) never stops MCP, it is a warning. Canonical terms: **GUI hook** (`start_gui`), **menu model** (items and actions).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Window with a menu (Priority: P1)

The user launches handsfree on a desktop. A window opens with a menu containing Quit. Choosing Quit, or closing the window, stops handsfree with exit code 0.

**Independent Test**: headless egui test renders the app and finds the menu items; a unit test maps the Quit action to a stop outcome.

**Acceptance Scenarios**:

1. **Given** a display, **When** handsfree starts with the GUI enabled, **Then** the window opens on the main thread while MCP serves.
2. **Given** the window, **When** the user chooses Quit or closes it, **Then** HTTP stops and the process exits 0.

### User Story 2 - No display or GUI off (Priority: P1)

On a server without a display, or with `gui.enabled = false`, handsfree runs as before.

**Acceptance Scenarios**:

1. **Given** no display, **When** the GUI hook runs, **Then** a warning is logged and MCP keeps running.
2. **Given** `gui.enabled = false`, **When** handsfree starts, **Then** the GUI hook is not called.

### Edge Cases

- Window closed while stdio clients are connected: handsfree stops (documented).
- GUI start fails after HTTP is bound: HTTP stays up.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | GUI setting | As a user, I want `gui.enabled` (default true) in the settings so that I can run without a GUI. | High | Open |
| FR-002 | Window on the main thread | As a user, I want an egui window opened by the GUI hook on the main thread so that the GUI works on every platform. | High | Open |
| FR-003 | Menu model | As a maintainer, I want the menu described as a toolkit-neutral model (items, labels, actions) so that the tray can mirror it. | High | Open |
| FR-004 | Quit | As a user, I want Quit, or closing the window, to stop handsfree cleanly (exit 0). | High | Open |
| FR-005 | GUI failure is a warning | As a user, I want a missing display to log a warning and leave MCP running. | High | Open |
| FR-006 | Tray blocker recorded | As the owner, I want the tray-icon blocker documented on the ticket and in the docs so that it is picked up with the right libraries. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Gate stays headless | 100% of GUI tests run without a display inside `make quality-gate`; tests that need a real window are `#[ignore]`. | Reliability | High | Open |
| NFR-002 | No new way to act | The GUI adds no tool or desktop action; it only controls handsfree itself. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|--------|--------|
| C-001 | Approved stack | Only eframe (egui) and egui_kittest, both in docs/tech-stack/README.md, are added. tray-icon is not added (system libraries missing). | Business | High | Open |
| C-002 | Main thread | The GUI runs on the main thread, outside the tokio runtime. | Technical | High | Open |

## Assumptions

- `gui.enabled` is added to the settings (group `gui`); the owner's draft had no GUI group, this is the smallest addition needed to run headless and in tests.
- Closing the window means quit, because there is no tray to hide into yet.
- egui-elegance theming is not applied in this mission (the doc is a placeholder).

## Success Criteria *(mandatory)*

- **SC-001**: With `gui.enabled = false` handsfree behaves exactly as before in 100% of test runs.
- **SC-002**: The headless menu test finds the Quit item in 100% of runs.
- **SC-003**: `make quality-gate` passes without a display.
