# Mission Specification: Main crate handsfree

**Mission Branch**: `feat/main-crate-handsfree`  
**Created**: 2026-11-20  
**Status**: Draft  
**Input**: Beads ticket hf-coy.1 "Main crate handsfree: one executable" (epic hf-coy, Core), ingested as a mission brief.

## Intent Summary

A person who wants to use handsfree runs one program, `handsfree`. On launch it makes the MCP server reachable over stdio and over HTTP and starts the desktop GUI. Settings are not implemented yet, so everything runs by default and nothing can be switched off; choosing what runs arrives with the settings ticket (hf-coy.2). The GUI start is a placeholder until the GUI epic lands. Today only a template server exists, and it serves HTTP only.

Primary actor: the person (or an AI client they connect) launching handsfree. Trigger: running the executable. Outcome: the enabled parts are running and reachable. Rule that always holds: the process never exposes MCP beyond the local machine unless the user opted in. Canonical terms: **transport** (stdio or HTTP) and **GUI** (the desktop interface, tray included). The owner has settled two points: the GUI start is a placeholder, and both transports run by default with no settings yet. The rest is drawn from the ticket and the project docs, and its assumptions are listed below.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Run handsfree (Priority: P1)

The user starts `handsfree`. MCP is available over stdio and over HTTP at the same time, and the GUI start hook runs. There are no options or settings to choose from.

**Why this priority**: this is the product's entry point; nothing else is usable without it.

**Independent Test**: launch, send an MCP tool-list request over stdio and over HTTP, and check that the same tools come back and the GUI start hook was invoked.

**Acceptance Scenarios**:

1. **Given** a normal environment, **When** the user launches `handsfree`, **Then** both transports answer MCP requests and the GUI start hook runs.
2. **Given** both transports are running, **When** the same request is sent over each, **Then** both return the same tool surface.

---

### User Story 2 - Clear failure and clean exit (Priority: P2)

When the setup cannot work, the user gets a plain message and a non-zero exit. When the client closes stdio or the user asks the process to stop, everything shuts down.

**Why this priority**: an agent driving a desktop must never be left running half-started.

**Independent Test**: launch with an unusable setup and with a busy port; close stdin on a running process.

**Acceptance Scenarios**:

1. **Given** the HTTP port is already in use, **When** the user launches, **Then** it exits non-zero naming the port, and stdio is not left running.
2. **Given** a running process, **When** the stdio client disconnects or a stop signal arrives, **Then** HTTP and the GUI also stop and the process exits.

---

### Edge Cases

- The HTTP port is busy: refused with a message naming the port.
- No display available: the GUI start cannot succeed. The MCP transports keep running and a warning is recorded (see Assumptions).
- Stdio enabled while anything else tries to write to standard output: it must not corrupt the MCP stream.
- Unknown command-line arguments: refused with a message naming them, since there are no options yet.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Single executable | As a user, I want one program named `handsfree` so that I start everything the same way. | High | Open |
| FR-002 | MCP over stdio | As a user, I want MCP served over stdio so that local AI clients can launch and talk to it. | High | Open |
| FR-003 | MCP over HTTP | As a user, I want MCP served over HTTP on a default port so that clients can connect to a running instance. | High | Open |
| FR-004 | Transports together | As a user, I want both transports at once with the same tool surface so that clients behave the same. | High | Open |
| FR-005 | GUI start hook | As a user, I want the GUI start hook invoked at launch so that the GUI epic can plug in; until then it is a placeholder. | High | Open |
| FR-006 | Fixed defaults | As a user, I want both transports and the GUI hook to run by default on a default HTTP port, with no options or environment settings yet, so that it works out of the box. | High | Open |
| FR-007 | Refuse unusable start | As a user, I want a clear message and non-zero exit for a busy port or unknown arguments so that failures are obvious. | Medium | Open |
| FR-008 | Clean shutdown | As a user, I want every running part to stop when stdio closes or a stop signal arrives so that nothing lingers. | Medium | Open |
| FR-009 | Single source of defaults | As the maintainer, I want the defaults defined in one place so that the settings from the sibling ticket can replace them without changing behavior. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Clean stdio stream | With stdio enabled, 100% of bytes on standard output are MCP protocol messages; logs go elsewhere. | Reliability | High | Open |
| NFR-002 | Local by default | With default settings the HTTP transport accepts connections from the local machine only (0 external interfaces); remote access needs an explicit opt-in. | Security | High | Open |
| NFR-003 | Traceable logs | 100% of log records written by handsfree's own code carry a run id; none contain secrets. Records from inside pmcp are out of scope: its logging is not configurable, so it is left alone. | Observability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Naming exception | The crate and the executable are both named `handsfree`, the one exception to the `hf-` prefix rule in docs/naming.md. | Technical | High | Open |
| C-002 | No new dependency | Only crates already in the workspace `Cargo.toml` are used (verified by a dependency diff in the final gate); any new crate or dependency needs the owner's approval first. | Business | High | Open |
| C-003 | Quality gate | `make quality-gate` passes; tests that drive the real desktop are excluded from it and run only on the remote test machine. | Technical | High | Open |
| C-004 | No new way to act | Starting the transports adds no new way to operate the desktop and weakens no safety rule in the charter or docs/security/. Verified by: the tool list equals the template's (test) and the reviewer's checklist. | Technical | High | Open |
| C-005 | No settings yet | This mission adds no options, environment variables or settings file; those belong to the settings ticket (hf-coy.2). | Business | Medium | Open |

### Key Entities *(include if feature involves data)*

- **Run defaults**: which transports run, the HTTP port, whether the GUI hook runs. Fixed in this mission; replaced by settings later.
- **Transport**: a way a client reaches the MCP server (stdio or HTTP).
- **Run id**: an identifier given to one launch of the process, carried by its log records.

## Assumptions

- The existing template server binary stays until the new executable is at parity; removing it is outside this mission.
- A GUI that fails to start (for example no display) does not stop MCP; it is reported as a warning. This is a reasoned default, not confirmed with the owner.
- The default HTTP port is 54321, taken from the owner's draft settings; the README quick start's 3000 is superseded by this mission's README update.
- Decided by the owner: "starts the GUI" is a placeholder start hook until the GUI epic lands; both transports run by default; settings are not implemented yet.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Launching with no options, a client gets the same tool list over stdio and over HTTP in 100% of test runs.
- **SC-002**: Launching with no options, the GUI start hook is invoked exactly once in 100% of test runs.
- **SC-003**: A busy HTTP port and an unknown argument each cause a non-zero exit with a message that names the cause, in 100% of test runs.
- **SC-004**: `make quality-gate` passes on the finished mission.
