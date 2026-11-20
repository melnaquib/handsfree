# Mission Specification: Main crate handsfree

**Mission Branch**: `feat/main-crate-handsfree`  
**Created**: 2026-11-20  
**Status**: Draft  
**Input**: Beads ticket hf-coy.1 "Main crate handsfree: one executable" (epic hf-coy, Core), ingested as a mission brief.

## Intent Summary

A person who wants to use handsfree runs one program, `handsfree`. On launch it makes the MCP server reachable over stdio and over HTTP, as configured, and starts the desktop GUI unless the user turned it off. Today only a template server exists, and it serves HTTP only.

Primary actor: the person (or an AI client they connect) launching handsfree. Trigger: running the executable. Outcome: the enabled parts are running and reachable. Rule that always holds: the process never exposes MCP beyond the local machine unless the user opted in. Canonical terms: **transport** (stdio or HTTP) and **GUI** (the desktop interface, tray included). The owner has not been asked to confirm this summary: it is drawn from the ticket, the README quick start and the project docs, and its assumptions are listed below.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Run handsfree with defaults (Priority: P1)

The user starts `handsfree` with no options. MCP is available over stdio and over HTTP at the same time, and the GUI starts.

**Why this priority**: this is the product's entry point; nothing else is usable without it.

**Independent Test**: launch with defaults, send an MCP tool-list request over stdio and over HTTP, and check that the same tools come back and the GUI start hook was invoked.

**Acceptance Scenarios**:

1. **Given** no options and no config, **When** the user launches `handsfree`, **Then** both transports answer MCP requests and the GUI start hook runs.
2. **Given** both transports are running, **When** the same request is sent over each, **Then** both return the same tool surface.

---

### User Story 2 - Choose what runs (Priority: P1)

The user turns transports and the GUI on or off with command-line options or environment settings, and picks the HTTP port.

**Why this priority**: the ticket requires "per settings"; headless and single-transport use are the main variants.

**Independent Test**: launch with each valid combination and check that exactly the chosen parts are running.

**Acceptance Scenarios**:

1. **Given** the GUI is switched off, **When** the user launches, **Then** the GUI start hook is not invoked and the transports still serve.
2. **Given** only stdio is enabled, **When** the user launches, **Then** no network port is opened.
3. **Given** an HTTP port is set, **When** the user launches, **Then** HTTP is served on that port.

---

### User Story 3 - Clear failure and clean exit (Priority: P2)

When the setup cannot work, the user gets a plain message and a non-zero exit. When the client closes stdio or the user asks the process to stop, everything shuts down.

**Why this priority**: an agent driving a desktop must never be left running half-started.

**Independent Test**: launch with an unusable setup and with a busy port; close stdin on a running process.

**Acceptance Scenarios**:

1. **Given** nothing would run (both transports and the GUI off), **When** the user launches, **Then** it exits non-zero with a message saying so.
2. **Given** the HTTP port is already in use, **When** the user launches, **Then** it exits non-zero naming the port, and stdio is not left running.
3. **Given** a running process, **When** the stdio client disconnects or a stop signal arrives, **Then** HTTP and the GUI also stop and the process exits.

---

### Edge Cases

- Both transports off, GUI on: allowed (GUI only); both off and GUI off is refused.
- No display available: the GUI cannot start. The MCP transports keep running and a warning is recorded (see Assumptions).
- Stdio enabled while anything else tries to write to standard output: it must not corrupt the MCP stream.
- Invalid port value or unknown option: refused with a message naming it.
- A setting given by both option and environment: the option wins.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Single executable | As a user, I want one program named `handsfree` so that I start everything the same way. | High | Open |
| FR-002 | MCP over stdio | As a user, I want MCP served over stdio when enabled so that local AI clients can launch and talk to it. | High | Open |
| FR-003 | MCP over HTTP | As a user, I want MCP served over HTTP on a port I choose when enabled so that clients can connect to a running instance. | High | Open |
| FR-004 | Transports together | As a user, I want both transports at once with the same tool surface so that clients behave the same. | High | Open |
| FR-005 | GUI start | As a user, I want the GUI started by default and switchable off so that headless use works. | High | Open |
| FR-006 | Run settings | As a user, I want to set each transport, the HTTP port and the GUI via options or environment, with defaults, options overriding environment, so that I control what runs. | High | Open |
| FR-007 | Refuse unusable setup | As a user, I want a clear message and non-zero exit for an invalid or empty setup or a busy port so that failures are obvious. | Medium | Open |
| FR-008 | Clean shutdown | As a user, I want every running part to stop when stdio closes or a stop signal arrives so that nothing lingers. | Medium | Open |
| FR-009 | Later settings file | As the maintainer, I want the run settings read through one place so that the settings file from the sibling ticket can feed it without changing behavior. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Clean stdio stream | With stdio enabled, 100% of bytes on standard output are MCP protocol messages; logs go elsewhere. | Reliability | High | Open |
| NFR-002 | Local by default | With default settings the HTTP transport accepts connections from the local machine only (0 external interfaces); remote access needs an explicit opt-in. | Security | High | Open |
| NFR-003 | Traceable logs | 100% of log records from the process carry a run id; none contain secrets. | Observability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Naming exception | The crate and the executable are both named `handsfree`, the one exception to the `hf-` prefix rule in docs/naming.md. | Technical | High | Open |
| C-002 | Approved stack only | Only technologies listed in docs/tech-stack/README.md are used; any new crate or dependency needs the owner's approval first. | Business | High | Open |
| C-003 | Quality gate | `make quality-gate` passes; tests that drive the real desktop are excluded from it and run only on the remote test machine. | Technical | High | Open |
| C-004 | No new way to act | Starting the transports adds no new way to operate the desktop and weakens no safety rule in the charter or docs/security/. | Technical | High | Open |
| C-005 | Independent of settings file | This mission works without the settings-file ticket (hf-coy.2) being finished. | Business | Medium | Open |

### Key Entities *(include if feature involves data)*

- **Run settings**: which transports are enabled, the HTTP port, whether the GUI starts. Comes from options, environment and defaults.
- **Transport**: a way a client reaches the MCP server (stdio or HTTP).
- **Run id**: an identifier given to one launch of the process, carried by its log records.

## Assumptions

- The existing template server binary stays until the new executable is at parity; removing it is outside this mission.
- A GUI that fails to start (for example no display) does not stop MCP; it is reported as a warning. This is a reasoned default, not confirmed with the owner.
- Default HTTP port and option names follow the README quick start (`--no-gui`, HTTP port via environment); exact names are settled in planning.
- [NEEDS CLARIFICATION: what "starts the GUI" delivers in this mission: a start hook with a placeholder until the GUI epic lands, or a minimal window or tray now] <!-- decision_id: 01M7X4VXH84F38T90F7369DQZF --> The requirements above assume the hook with a placeholder.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Launching with defaults, a client gets the same tool list over stdio and over HTTP in 100% of test runs.
- **SC-002**: Each of the 7 valid combinations of stdio, HTTP and GUI (all except none enabled) results in exactly the chosen parts running, in 100% of test runs.
- **SC-003**: Both refused setups (nothing enabled; busy port) exit non-zero with a message that names the cause, in 100% of test runs.
- **SC-004**: `make quality-gate` passes on the finished mission.
