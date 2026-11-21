# Mission Specification: About dialog

**Mission Branch**: `feat/gui-about`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.2 "Tray menu: About dialog" (epic hf-kkz, GUI).

## Intent Summary

The person running handsfree chooses About in the menu and sees a small window with the name, version, licence and project link. It is read-only and adds no way to act. The tray backend (hf-kkz.1) is not built yet, so the item is in the window menu and uses the shared menu model that the tray will mirror.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See what version is running (Priority: P1)

The user opens About to check the version and licence.

**Acceptance Scenarios**:

1. **Given** the handsfree window, **When** the user chooses About, **Then** a window shows the name `handsfree`, the version, the licence (Apache-2.0) and the project link.
2. **Given** the About window is open, **When** the user closes it, **Then** it disappears and nothing else changes.

### Edge Cases

- Choosing About twice shows one window.
- Version and licence come from the build (Cargo package data), not hard-coded text.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Menu entry | As a user, I want an About item in the menu that opens the About window. | High | Open |
| FR-002 | Content | As a user, I want the About window to show name, version, licence and project link. | High | Open |
| FR-003 | Build data | As a user, I want version, licence and link taken from the crate's package data so they cannot drift. | High | Open |
| FR-004 | Close | As a user, I want to close the About window without side effects. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | Headless tests | 100% of About tests run without a display in the gate. | Reliability | High | Open |
| NFR-002 | Read only | The About window performs 0 actions besides closing. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | No new dependency | Only crates already in the workspace are used. | Technical | High | Open |
| C-002 | Shared menu model | The item is added to `menu_items()` so the tray can mirror it. | Technical | High | Open |

## Assumptions

- The project link is shown as text (no browser launch; opening links belongs to the Help ticket).
- The crate inherits `repository` from the workspace so the link is available at build time.

## Success Criteria *(mandatory)*

- **SC-001**: The headless test finds the About item and, after choosing it, the version text in 100% of runs.
- **SC-002**: `make quality-gate` passes without a display.
