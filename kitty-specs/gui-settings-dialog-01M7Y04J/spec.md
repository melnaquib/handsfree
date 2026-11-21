# Mission Specification: Settings dialog

**Mission Branch**: `feat/gui-settings-dialog`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.4 "Settings dialog" (epic hf-kkz, GUI).

## Intent Summary

The person running handsfree opens a Settings dialog from the menu, sees every setting in the schema grouped as MCP, logs, screenshots, permissions, run, LLM, jev and GUI, changes them, and saves to the settings file. Invalid values are refused with a message and nothing is written. API keys are entered as environment variable names only. Changes take effect the next time handsfree starts. The dialog only edits the settings file; it adds no way to act on the desktop. The tray menu (hf-kkz.1 backend) is not built yet, so the dialog is opened from the window menu.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Edit and save settings (Priority: P1)

The user chooses Settings in the menu, edits fields, presses Save. The file is written and the dialog closes.

**Acceptance Scenarios**:

1. **Given** the dialog open, **When** the user changes a value and saves, **Then** the settings file holds the new value and loading it returns the same settings.
2. **Given** the dialog open, **When** the user cancels, **Then** nothing is written.

### User Story 2 - Invalid input is refused (Priority: P1)

**Acceptance Scenarios**:

1. **Given** port 0, an `after_time` expiry with no duration, or an API key pasted in a variable-name field, **When** the user saves, **Then** the dialog stays open, shows which setting is wrong, and the file is unchanged.

### Edge Cases

- The settings file cannot be written: the error is shown, the dialog stays open.
- The dialog shows the restart note: "Changes apply the next time handsfree starts."

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Menu entry | As a user, I want a Settings item in the menu that opens the dialog. | High | Open |
| FR-002 | Every setting shown | As a user, I want every setting of the schema (all groups) shown and editable with a label naming it. | High | Open |
| FR-003 | Save | As a user, I want Save to validate and write the settings file with confy. | High | Open |
| FR-004 | Refuse invalid | As a user, I want an invalid value refused with the setting named, with nothing written. | High | Open |
| FR-005 | Cancel | As a user, I want Cancel to discard edits. | Medium | Open |
| FR-006 | Key names only | As a user, I want API key fields labelled as variable names, and a pasted key refused without being shown back. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Headless tests | 100% of dialog tests run without a display in `make quality-gate`. | Reliability | High | Open |
| NFR-002 | No secrets | No setting value that failed the variable-name check appears in any message or log. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | No new dependency | Only crates already in the workspace are used. | Business | High | Open |
| C-002 | Single schema | The dialog edits the `Settings` type from hf-coy.2; it defines no second schema. | Technical | High | Open |

## Assumptions

- Edits take effect at the next start; running transports are not reconfigured (stated in the dialog).
- Folder settings are edited as text paths.

## Success Criteria *(mandatory)*

- **SC-001**: The headless test finds a labelled control for every group and setting in 100% of runs.
- **SC-002**: Save with an invalid value leaves the file byte-identical in 100% of tests.
- **SC-003**: `make quality-gate` passes without a display.
