# Mission Specification: Record, pause and stop menu section

**Mission Branch**: `feat/gui-run-control`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.5 "Tray menu: record / pause / stop section" (epic hf-kkz, GUI).

## Intent Summary

The person running handsfree uses Record, Pause and Stop menu items to drive the run and record control. The run and capture engines do not exist yet (epics Run and Capture), so this mission delivers the state machine, the menu items with correct enabled states, and a `RunControl` trait with a placeholder implementation that the engines will replace. The tray backend (hf-kkz.1) is not built yet, so the items are in the window menu via the shared menu model.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Control a recording (Priority: P1)

The user starts, pauses, resumes and stops recording from the menu.

**Acceptance Scenarios**:

1. **Given** idle, **When** the user chooses Record, **Then** state becomes Recording and the control is told to record.
2. **Given** recording, **When** the user chooses Pause, **Then** state becomes Paused; choosing Record resumes it.
3. **Given** recording or paused, **When** the user chooses Stop, **Then** state becomes Idle.
4. **Given** idle, **When** the menu is shown, **Then** Pause and Stop are disabled.

### Edge Cases

- A control failure keeps the old state and shows a short message.
- Invalid transitions are impossible from the menu (items disabled) and ignored if forced.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Menu items | As a user, I want Record, Pause and Stop items in the menu. | High | Open |
| FR-002 | State machine | As a user, I want a Idle/Recording/Paused state machine with the transitions above. | High | Open |
| FR-003 | Enabled states | As a user, I want items enabled only when their transition is valid. | High | Open |
| FR-004 | Control hook | As a user, I want a `RunControl` trait the menu drives, with a placeholder that logs, so the Run and Capture engines can plug in. | High | Open |
| FR-005 | Failure shown | As a user, I want a control failure to leave the state unchanged and show a message. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | Headless tests | 100% of tests run without a display in the gate. | Reliability | High | Open |
| NFR-002 | No new way to act | The menu only calls the `RunControl` hook; it performs no desktop action itself. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | No new dependency | Only crates already in the workspace are used. | Technical | High | Open |
| C-002 | Shared menu model | Items and their enabled rule live in `menu.rs` so the tray can mirror them. | Technical | High | Open |

## Assumptions

- The kill switch (also to be reachable from the tray per hf-kkz.1) is a separate concern and is not part of this ticket.
- Pause then Record resumes; there is no separate Resume item.
- The placeholder control only logs and always succeeds.

## Success Criteria *(mandatory)*

- **SC-001**: Every valid and invalid transition is covered by a unit test in 100% of runs.
- **SC-002**: The headless menu test shows Record, Pause, Stop with the right enabled states.
- **SC-003**: `make quality-gate` passes without a display.
