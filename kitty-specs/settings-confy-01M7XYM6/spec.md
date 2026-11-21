# Mission Specification: Settings with confy

**Mission Branch**: `feat/settings-confy`
**Created**: 2026-11-21
**Status**: Draft
**Input**: Beads ticket hf-coy.2 "Settings: load and save using confy" (epic hf-coy, Core).

## Intent Summary

handsfree reads its settings from a file, using confy, and can save them back. Today every value is a hard-coded default in one module. The settings file becomes the source of those values, with the same defaults when the file or a key is missing. Primary actor: the person (or the GUI settings dialog, ticket hf-kkz.4) changing how handsfree runs. Trigger: launching handsfree, or saving from code. Outcome: the run follows the file. Rules that always hold: HTTP stays loopback only; the file never holds a secret (API keys are named by environment variable only); an unknown key is reported, never silently dropped. Canonical terms: **settings** (the typed values), **settings file** (the confy file on disk).

The schema is the owner's draft from the ticket (groups mcp, logs, screenshots, permissions, run, llm, jev). Only the `mcp` group changes behaviour in this mission; the other groups are stored, validated and available to later tickets.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Run with settings (Priority: P1)

The user edits the settings file (or leaves it absent) and starts handsfree. MCP stdio and HTTP follow `mcp.stdio`, `mcp.http.enabled` and `mcp.http.port`. With no file, everything runs as before on port 54321.

**Why this priority**: it replaces the hard-coded defaults, which the GUI dialog and later tickets need.

**Independent Test**: launch with no file, with a file that sets another port, and with a file that disables HTTP.

**Acceptance Scenarios**:

1. **Given** no settings file, **When** handsfree starts, **Then** it behaves as the previous release (both transports, port 54321) and the file is created with defaults.
2. **Given** a file with `mcp.http.port` set to another port, **When** handsfree starts, **Then** HTTP listens on that port, on loopback only.
3. **Given** a file that omits some keys, **When** handsfree starts, **Then** the omitted keys use their defaults.

### User Story 2 - Bad settings are reported (Priority: P1)

The user has a typo, an unknown key or an invalid value in the file. handsfree names the problem and the file, and exits non-zero without starting.

**Independent Test**: load files with an unknown key, an invalid port, an API key pasted where a variable name belongs.

**Acceptance Scenarios**:

1. **Given** an unknown key, **When** loading, **Then** the error names the key and the file.
2. **Given** an invalid value (port 0, `after_time` expiry with no duration, an `api_key_env` that is not a variable name), **When** loading, **Then** the error names the setting.

### Edge Cases

- The file does not exist: defaults are used and the file is written.
- The file is empty: all defaults.
- The settings file cannot be written (read-only): load still works; saving reports an error.
- Settings are saved then loaded: the values are equal.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Typed settings | As a maintainer, I want one typed `Settings` value with the groups mcp, logs, screenshots, permissions, run, llm and jev so that every ticket reads the same schema. | High | Open |
| FR-002 | Load and save with confy | As a user, I want settings loaded from and saved to a confy file so that my choices persist. | High | Open |
| FR-003 | Defaults for missing | As a user, I want a missing file or key to use its default so that a partial file works. | High | Open |
| FR-004 | Unknown keys reported | As a user, I want an unknown key reported with its name and the file so that typos are not silently ignored. | High | Open |
| FR-005 | Validation | As a user, I want invalid values (port 0, `after_time` without a duration, `api_key_env` not a variable name) rejected with the setting named so that a bad file cannot start a bad run. | High | Open |
| FR-006 | Run follows mcp settings | As a user, I want `mcp.stdio`, `mcp.http.enabled` and `mcp.http.port` to decide what handsfree serves so that I control it from the file. | High | Open |
| FR-007 | Settings are the single source | As a maintainer, I want the hard-coded defaults module replaced by `Settings::default()` so that there is one source of defaults. | Medium | Open |
| FR-008 | Config path override | As a tester, I want the settings file path overridable (environment variable `HANDSFREE_CONFIG`) so that tests never touch the user's file. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Local by default | With any settings value, the HTTP transport binds loopback only (0 external interfaces); there is no bind-address setting. | Security | High | Open |
| NFR-002 | No secrets in the file | 100% of `api_key_env` values are variable names, never keys; no setting stores a secret and none is logged. | Security | High | Open |
| NFR-003 | Clear errors | 100% of load failures are one line naming the file and the setting or key. | Usability | Medium | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Approved stack | Only confy and directories (both in docs/tech-stack/README.md) are added; serde is already a workspace dependency. | Business | High | Open |
| C-002 | Quality gate | `make quality-gate` passes; tests never read or write the user's real settings file. | Technical | High | Open |
| C-003 | Scope | hf-coy.3 (exit on stdio EOF only when HTTP is off) and the GUI dialog (hf-kkz.4) are separate tickets. | Business | Medium | Open |

### Key Entities

- **Settings**: groups mcp, logs, screenshots, permissions, run, llm, jev with defaults.
- **Permission expiry**: never, each_session, instantly, after_time (then `expire_after` seconds).

## Assumptions

- The file format is confy's default (TOML), at the platform config directory (`handsfree/settings.toml`), via confy; `HANDSFREE_CONFIG` overrides the full path.
- Draft values with spaces ("each session") are written `each_session` and `after_time` in the file.
- `logs.folder` and `screenshots.folder` default to `logs` and `recordings` under the platform config directory (the draft's `~~/config/handsfree/...`), resolved with `directories`. They are stored, not yet used.
- `screenshots` keeps `folder` (the draft's `dir`/`folder` question is settled as `folder`).
- `permissions.remember_permissions_across_sessions` (`run.remember_permissions_across_sessions` in the draft) is kept as drafted although it overlaps `permissions.expire`; the overlap is left to a later decision.
- Unknown keys are reported by rejecting the file (`deny_unknown_fields`), not by a warning, so a typo is never silent.

## Success Criteria *(mandatory)*

- **SC-001**: With no file, handsfree behaves as before in 100% of test runs and creates the file.
- **SC-002**: A file changing the port makes HTTP listen there in 100% of test runs.
- **SC-003**: An unknown key and each invalid value produce a non-zero exit naming the cause in 100% of test runs.
- **SC-004**: `make quality-gate` passes.
