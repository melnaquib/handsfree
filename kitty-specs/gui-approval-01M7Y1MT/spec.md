# Mission Specification: Approval dialog

**Mission Branch**: `feat/gui-approval`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.6 "Approval dialog for approve, handoff, checkpoint" (epic hf-kkz, GUI).

## Intent Summary

When an approval step runs, or policy needs a human, a dialog asks the person to Approve or Deny. Only the human can grant: the decision path exists only inside the GUI, and the code that asks (and any MCP tool) holds a requester that can ask but never answer. Anything not explicitly approved is denied: a closed GUI, a dropped request or a timeout all mean Denied. The Run engine that will raise requests does not exist yet, so this mission delivers the channel, the dialog and the default-deny rules.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A human decides (Priority: P1)

A step needs approval; the dialog appears; the person approves or denies; the asker gets the decision.

**Acceptance Scenarios**:

1. **Given** a request of kind approve, handoff or checkpoint, **When** the GUI is running, **Then** a dialog shows the kind and message with Approve and Deny buttons.
2. **Given** the dialog is shown, **When** the user chooses Approve or Deny, **Then** the requester receives that decision.
3. **Given** the GUI closes or the request times out, **When** a request is pending, **Then** the requester receives Denied.
4. **Given** two requests arrive, **When** they are shown, **Then** one at a time in arrival order.

### Edge Cases

- A request raised while no GUI runs is denied when the inbox is dropped.
- Ids are unique per run so a decision always matches its request.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Request channel | As a user, I want a channel where code can raise approval requests of kind approve, handoff or checkpoint and wait for a decision. | High | Open |
| FR-002 | Only the human answers | As a user, I want the answering side to exist only in the GUI inbox; the requester side can only ask. | High | Open |
| FR-003 | Dialog | As a user, I want a dialog showing kind and message with Approve and Deny. | High | Open |
| FR-004 | Default deny | As a user, I want closed GUI, dropped request and timeout to yield Denied. | High | Open |
| FR-005 | Queue | As a user, I want multiple requests to be shown one at a time in order. | High | Open |
| FR-006 | App wiring | As a user, I want the app to poll the inbox and show the dialog, with the inbox passed in through the launcher. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | No self approval | 0 public functions on the requester side can produce a decision; verified by tests that the only way to decide is through the inbox. | Security | High | Open |
| NFR-002 | Headless tests | 100% of tests run without a display in the gate. | Reliability | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | No new dependency | Only the standard library and existing crates are used. | Technical | High | Open |
| C-002 | Charter safety | Anything that acts needs an approval path the model cannot self-approve (charter). | Technical | High | Open |

## Assumptions

- The Run engine will hold the `ApprovalRequester`; until then `main` creates the channel and keeps the requester unused.
- A timeout is chosen by the asker through `wait_timeout`; `wait` blocks until the GUI answers or closes.
- The dialog is modal in spirit (always on top of the window) but egui has no true modal; the request stays pending until answered.

## Success Criteria *(mandatory)*

- **SC-001**: Approve, Deny, closed-inbox and timeout paths return the expected decision in 100% of tests.
- **SC-002**: The headless dialog test shows the kind, the message, Approve and Deny.
- **SC-003**: `make quality-gate` passes without a display.
