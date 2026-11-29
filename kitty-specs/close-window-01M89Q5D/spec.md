# Mission Specification: Close a window

**Mission Branch**: `feat/close-window`
**Created**: 2026-11-25
**Status**: Draft
**Input**: Beads ticket hf-vfj.7 "Close a window (close_window step)" (epic hf-vfj, Driver a11y: actions); brief `.kittify/mission-brief.md` with the experiment result.

## Intent Summary

A caller (the model, through a plan) asks the accessibility driver to close one window by its window id. The driver presses the window's own Close button when the accessibility tree has one; if not, it asks xa11y to close the window (works for X11 windows only). Like every action it goes through the one enforcement path: default policy asks the human, the approval names the window, the result is honest about what was verified, and the audit records it. Closing can raise a "save changes?" prompt in the app, so the driver reports that the close was requested, not that the window is gone.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Close a window with a Close button (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a window id from the driver and a window whose tree has a button named Close, **When** the caller runs `close_window` on it and the human approves, **Then** the Close button is pressed and the result says dispatched with the method used.
2. **Given** the policy asks and nobody grants, **Then** nothing is sent and the audit has one refused record.

### User Story 2 - Fallback and honest failure (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a window with no Close button, **When** `close_window` runs and is approved, **Then** xa11y `Element::close()` is tried.
2. **Given** that also fails as unsupported (a native Wayland window), **Then** the result is a clear "cannot close this window with accessibility alone" error and nothing else is attempted.

### Edge Cases

- A stale or unknown window id, or a node id that is not a window, is refused before policy (as every action).
- More than one button named Close inside the window: the first in tree order is used (window chrome comes before content). Parent links are not used: on a real provider they did not lead back to the window (found by testing on GNOME).
- The window may stay open (save prompt): the result is `Unverifiable` with that reason; the caller lists windows again to see.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Step | As a caller, I want an act step `close_window` taking a window id, registered with `step_act!`, so that it is in `driver_caps` and callable in a sequence. | High | Open |
| FR-002 | Close button first | As a caller, I want the window's Close button (role button, name "Close", the first match in the window's subtree in tree order) pressed through its accessibility action. | High | Open |
| FR-003 | xa11y fallback | As a caller, I want `Element::close()` tried when there is no Close button, and a clear unsupported error when that fails as unsupported. | High | Open |
| FR-004 | One enforcement path | As a user, I want the action to be an `ActionKind` with validation of the window id, policy (default ask), an approval text that names the window, and an audit record. | High | Open |
| FR-005 | Honest result | As a caller, I want `dispatched` and `verified: Unverifiable` with a reason that names the method used and says the window may stay open. | High | Open |
| FR-006 | Docs | As a maintainer, I want the a11y driver docs to list the step, its two methods and the limits. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | Default deny | With the default policy, 100% of close calls ask the human; none runs silently. | Security | High | Open |
| NFR-002 | Tests | Behaviour is tested on the mock provider in the gate (0 display tests); the step is covered by the per-step enforcement matrix test. | Quality | High | Open |
| NFR-003 | Bounded search | The Close button search is rooted at the window, so it never leaves its subtree. | Reliability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | No new dependency | No crate is added. | Technical | High | Open |
| C-002 | Out of scope | Window-manager protocols, key chords (input crate) and process kill are separate tickets. | Business | High | Open |

## Assumptions

- Only a window id is accepted (a node id of a non-window is refused); closing a window that has unsaved work is the user's decision through the app's own prompt.
- The Close button name is matched exactly as `Close` (English UI); other locales fall through to the fallback and then the unsupported error. Noted as a known limit in the docs.

## Success Criteria *(mandatory)*

- **SC-001**: Mock-provider tests cover the button path, the fallback, the unsupported error and the approval refusal in 100% of gate runs.
- **SC-002**: `make quality-gate` passes.
