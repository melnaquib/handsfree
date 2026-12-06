# Mission Specification: Approval timeout and sequence approval settings

**Mission Branch**: `feat/approval-settings`  
**Created**: 2026-12-06  
**Status**: Draft  
**Input**: Bead hf-vfj.8, "Settings: approval timeout (default 120 s) and sequence approval mode".

## Domain Language

- **Approval timeout**: how long the host waits for the human to answer an approval request before the request counts as refused. Seconds, greater than 0, default 120.
- **Sequence approval mode** (`ApprovalMode` in `hf-driver`; `SequenceApproval` in `hf-config`): how a sequence of steps is approved. `none`, `at_start` (default), `per_step_act`, `per_step`, ordered loosest to strictest. A call may only tighten it (`ApprovalMode::tighten`).
- **Settings**: the `hf-config` crate's `Settings`; the two values live in its `Run` group.
- **Avoid**: "Policy" (no such type exists), `with_approval_timeout`, `with_sequence_approval`, `per_op` (the variant is `per_step`).

## Drift from the ticket

The ticket text is older than the code. It names a `Policy` builder with `with_approval_timeout` and `with_sequence_approval`; neither exists. It lists the modes `none | at_start | per_op`; the real variants are `none`, `at_start`, `per_step_act`, `per_step`. The sequence mode is read through `Driver::sequence_approval()`. This mission delivers the intent against the real code.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The two values are settings (Priority: P1)

The owner sets `run.approval_timeout_secs` and `run.sequence_approval` in the settings file and the application reads them.

**Why this priority**: without them the values are hard-coded.

**Independent Test**: parse settings TOML strings and compare with the expected structs.

**Acceptance Scenarios**:

1. **Given** a settings file without the keys, **When** it is loaded, **Then** the timeout is 120 and the mode is `at_start`.
2. **Given** a file with `approval_timeout_secs = 30` and `sequence_approval = "per_step"`, **When** it is loaded, **Then** those values are read.
3. **Given** settings with these values, **When** saved and reloaded, **Then** they are unchanged.
4. **Given** `approval_timeout_secs = 0`, **When** loaded or saved, **Then** it is refused with an error naming `run.approval_timeout_secs`.
5. **Given** an unknown mode name (`per_op`) or an unknown key, **When** loaded, **Then** it is an error, never silently dropped.

---

### User Story 2 - The settings dialog edits them (Priority: P1)

The settings dialog shows the approval timeout and the sequence approval mode in the Run group and saves them.

**Why this priority**: the owner edits settings in the dialog, not in the file.

**Independent Test**: kittest harness finds both labels; a draft with timeout 0 is refused and nothing is written; a valid change is saved and reloaded.

**Acceptance Scenarios**:

1. **Given** the Permissions and Run tab, **When** shown, **Then** it has "Approval timeout (s)" and "Sequence approval" controls with the current values.
2. **Given** a changed mode and timeout, **When** saved, **Then** the file holds them.
3. **Given** timeout 0 in the draft, **When** saved, **Then** the save is refused with `invalid setting` and no file is written.

---

### User Story 3 - The a11y driver uses the mode (Priority: P1)

The host hands the settings to the accessibility driver. Its `sequence_approval()` returns the configured mode and the timeout can be read from it.

**Why this priority**: it is the point of the ticket: the configured mode governs sequences.

**Independent Test**: build the driver with a mode and timeout and read both back; the default driver returns `at_start` and 120 s.

**Acceptance Scenarios**:

1. **Given** `A11yDriver::with_approval(PerStep, 30 s)`, **When** `sequence_approval()` is called, **Then** it is `PerStep`; `approval_timeout()` is 30 s.
2. **Given** a driver built without it, **Then** the mode is `at_start` and the timeout 120 s.
3. **Given** the configured mode `PerStep` and a call asking `None`, **When** `run_sequence` combines them, **Then** the result stays `PerStep` (a call only tightens).
4. **Given** `Settings`, **When** the host builds its run configuration, **Then** the mode and timeout of `Settings` reach the driver without conversion code in the host.

---

### Edge Cases

- Older settings files without the keys keep loading.
- A very large timeout is accepted (u64); the dialog limits the control to 1 to 86400.
- The two enums stay in step: a test checks every `SequenceApproval` variant maps to the `ApprovalMode` variant with the same serde name.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Settings keys with defaults | As the owner, I want `run.approval_timeout_secs` (default 120) and `run.sequence_approval` (default `at_start`) in the config file, missing keys using defaults and unknown keys an error. | High | Open |
| FR-002 | Validation | As the owner, I want a timeout of 0 refused on load and on save, naming `run.approval_timeout_secs`. | High | Open |
| FR-003 | Dialog | As the owner, I want both values in the settings dialog, saved and validated like the others. | High | Open |
| FR-004 | Driver gets the mode | As a host, I want `A11yDriver` to take the mode and timeout so `sequence_approval()` returns the mode and the timeout is readable. | High | Open |
| FR-005 | Host hands them over | As a host, I want `Settings` mapped to those driver values without a new crate dependency. | Medium | Open |
| FR-006 | Docs | As a reader, I want the settings and driver docs to list the new keys and the driver constructor. | Medium | Open |

### Non-Functional Requirements

| ID | Requirement | Threshold | Status |
|----|-------------|-----------|--------|
| NFR-001 | Existing behaviour unchanged | Default `Settings` and default `A11yDriver` behave as before apart from the two new defaults 120 s and `at_start` | Open |
| NFR-002 | No new crate | `Cargo.lock` unchanged | Open |

### Constraints

| ID | Constraint | Status |
|----|------------|--------|
| C-001 | Do not use `OrExpr` or `PlanExpr`. | Active |
| C-002 | Do not wire the approval dialog into the driver (bead hf-kkz.11). The timeout is only stored and readable here. | Active |

## Success Criteria

- Config parse, defaults and validation tests pass in `hf-config`; the dialog tests pass in `hf-gui`; driver tests pass in `hf-driver-a11y`.
- `cargo clippy -D warnings` is clean for the touched crates.
