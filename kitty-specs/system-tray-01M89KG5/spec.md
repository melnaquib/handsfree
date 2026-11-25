# Mission Specification: System tray

**Mission Branch**: `feat/system-tray`
**Created**: 2026-11-25
**Status**: Draft
**Input**: Beads ticket hf-kkz.1 "System tray" (epic hf-kkz, GUI); brief `.kittify/mission-brief.md`.

## Intent Summary

The person running handsfree sees a tray icon. Its menu is the same menu as the window's (Record, Pause, Stop, Settings, About, Help, Quit) and choosing an item does exactly what choosing it in the window does. This makes the record controls and the kill switch (Stop, Quit) reachable while the window is hidden or behind other windows. The tray is a thin backend over the existing toolkit-neutral menu model (`menu_items()`, `MenuAction`) and is kept out of the quality gate. Where no tray host exists (GNOME without an AppIndicator extension), handsfree still runs with its window.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Control recording from the tray (Priority: P1)

The user starts, pauses and stops recording from the tray menu without opening the window.

**Acceptance Scenarios**:

1. **Given** handsfree is idle, **When** the user chooses Record in the tray menu, **Then** the run state changes exactly as when Record is chosen in the window.
2. **Given** handsfree is recording, **When** the user chooses Pause or Stop, **Then** the state changes as in the window.
3. **Given** the state does not allow an item (Pause while idle), **Then** the item is disabled in the tray menu, as in the window.

### User Story 2 - Kill switch and other items (Priority: P1)

The user can stop handsfree from the tray at any time.

**Acceptance Scenarios**:

1. **Given** handsfree is running, **When** the user chooses Quit in the tray menu, **Then** handsfree stops as when Quit is chosen in the window.
2. **Given** the tray menu, **When** the user chooses Settings, About or Help, **Then** the same dialog or document opens as from the window.

### User Story 3 - No tray, no problem (Priority: P2)

On a desktop without a tray host, handsfree still starts and works.

**Acceptance Scenarios**:

1. **Given** the tray cannot be created (no host, missing library, init error), **When** handsfree starts, **Then** it logs one warning that names the cause and keeps running with its window and server.

### Edge Cases

- The tray menu is built from `menu_items()`; a new menu action added later appears in the tray without tray-specific code beyond its icon-free label.
- Enabled and disabled items follow the same rule function as the window (`is_enabled`), updated when the run state changes.
- A tray event after the application started shutting down is ignored.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Tray icon and menu | As a user, I want a tray icon whose menu lists every item of `menu_items()` in order, so that the tray and the window never disagree. | High | Open |
| FR-002 | Same actions | As a user, I want choosing a tray item to produce the same `MenuAction` as the window and be applied by the same code, so that behaviour is identical. | High | Open |
| FR-003 | Run control and kill switch | As a user, I want Record, Pause, Stop and Quit reachable from the tray at all times. | High | Open |
| FR-004 | Item state | As a user, I want items the run state does not allow to be disabled in the tray, updated when the state changes. | Medium | Open |
| FR-005 | Safe fallback | As a user, I want handsfree to keep running, with one logged warning, when the tray cannot be created or later fails. | High | Open |
| FR-006 | Opt-in build | As a maintainer, I want the tray backend (the only code that needs `tray-icon`, GTK or a display) kept out of `make quality-gate`, and the way to build and run it documented. | High | Open |
| FR-007 | Toolkit-neutral glue | As a maintainer, I want the mapping from a tray choice to a `MenuAction`, and the item enable rules, in toolkit-neutral code covered by unit tests in the gate. | High | Open |
| FR-008 | Docs | As a user, I want the user docs to say what the tray shows, how to see it on GNOME (AppIndicator extension), and what happens without one. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | Gate independence | `make quality-gate` (fmt, clippy `-D warnings`, `cargo test --all-features`) builds and passes with 0 uses of GTK, `tray-icon` or a display. | Reliability | High | Open |
| NFR-002 | No GUI tests | 0 tests start a tray or need a display; the tray backend is checked by hand on a desktop. | Reliability | High | Open |
| NFR-003 | Failure isolation | 100% of tray errors (creation, event delivery) are logged and never stop handsfree or panic. | Reliability | High | Open |
| NFR-004 | Code quality | No unwrap/expect in non-test code; public items documented; typed errors (thiserror). | Technical | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | Named dependency | The `tray-icon` crate named in the ticket is the only new dependency; the backend choice (GTK AppIndicator or StatusNotifierItem) is made in the plan with the reason recorded. | Technical | High | Open |
| C-002 | Shared menu model | The tray uses `menu_items()`, `MenuAction` and `is_enabled`; no second menu definition. | Technical | High | Open |
| C-003 | Licence | Apache-2.0 compatible dependencies only. | Business | High | Open |

## Assumptions

- GNOME shows a tray icon only with an AppIndicator/StatusNotifier shell extension. Without one the icon is simply not visible; this is not an error handsfree can detect reliably, so FR-005 covers creation failures only.
- The icon image can be a small built-in bitmap generated or embedded in the crate; a designed icon is not part of this mission.
- The tray does not add a "show window" item: the window's menu model has none, and adding actions is a separate ticket.
- The system libraries are installed on the dev machine now (`gtk+-3.0`, `ayatana-appindicator3-0.1`); the plan decides whether the chosen backend needs them.

## Success Criteria *(mandatory)*

- **SC-001**: The unit tests for the tray glue (menu mapping, enable rules) pass in 100% of gate runs without a display.
- **SC-002**: `make quality-gate` passes on a machine without GTK dev packages.
- **SC-003**: On the owner's GNOME desktop with an AppIndicator extension, the icon appears and Record, Pause, Stop and Quit work from its menu (manual check recorded in the review).
