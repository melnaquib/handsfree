# Mission Specification: Help menu item

**Mission Branch**: `feat/gui-help`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-kkz.3 "Tray menu: Help" (epic hf-kkz, GUI).

## Intent Summary

The person running handsfree chooses Help in the menu and the user docs (docs/help/) open in their default program: the local README when the docs are next to the program or in the working directory, otherwise the project's help page URL. Opening uses the `opener` crate (in the tech stack) behind a small trait so tests never launch anything. The tray backend (hf-kkz.1) is not built yet, so the item is in the window menu via the shared menu model.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open the user docs (Priority: P1)

The user wants help and chooses Help.

**Acceptance Scenarios**:

1. **Given** docs/help/README.md exists in the working directory or beside the executable, **When** the user chooses Help, **Then** that file is opened with the system default program.
2. **Given** no local docs exist, **When** the user chooses Help, **Then** the project help URL is opened.
3. **Given** the system cannot open it, **When** the user chooses Help, **Then** a short message is shown in the window and nothing crashes.

### Edge Cases

- Choosing Help repeatedly opens the target each time.
- The URL is built from the package repository data, not hard-coded.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Menu entry | As a user, I want a Help item in the menu. | High | Open |
| FR-002 | Open local docs | As a user, I want Help to open docs/help/README.md when it can be found. | High | Open |
| FR-003 | Fallback to URL | As a user, I want Help to open the project help URL when no local docs exist. | High | Open |
| FR-004 | Failure shown | As a user, I want a failure to open to be shown as a short message, not a crash. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | Nothing launched in tests | 100% of tests use a fake opener; 0 external programs are started by the gate. | Reliability | High | Open |
| NFR-002 | Only opens docs | Help opens only the docs file or the project help URL, never arbitrary input. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | Approved stack | Only `opener`, listed in docs/tech-stack/README.md, is added. | Technical | High | Open |
| C-002 | Shared menu model | The item is in `menu_items()` so the tray can mirror it. | Technical | High | Open |

## Assumptions

- Local docs are searched in: the working directory, the executable's directory, and two directories above the executable (a cargo target dir inside a checkout).
- The URL is the package repository link plus `/tree/main/docs/help`.

## Success Criteria *(mandatory)*

- **SC-001**: With a temp docs folder the fake opener receives the local path in 100% of runs; without it, the URL.
- **SC-002**: `make quality-gate` passes without launching anything.
