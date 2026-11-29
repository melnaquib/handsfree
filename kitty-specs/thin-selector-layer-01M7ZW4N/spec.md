# Mission Specification: Thin selector layer over xa11y

**Mission Branch**: `feat/thin-selector-layer`  
**Created**: 2026-11-21  
**Status**: Draft  
**Input**: Beads ticket hf-y0w.8 "Thin selector layer: delegate parsing and matching to xa11y" (epic hf-y0w "Driver a11y: read"), ingested as a mission brief.

## Intent Summary

The a11y read driver (crate `hf-driver-a11y`, merged on `feat/driver-a11y-read`) re-implemented xa11y's selector grammar, matcher, fake backend and bounded tree walk in about 2200 lines. The owner decided that filters and selectors must work "the xa11y way" and that our layer must be very thin. This mission makes the driver a thin wrapper over xa11y: selector strings go to xa11y unchanged, xa11y parses and matches them (with its native fast paths and per-segment `:nth`), xa11y captures bounded trees, and tests run on xa11y's in-memory mock provider. Primary actor: a caller of the driver (step engine, MCP read tools, later). Trigger: a read call. Outcome: the same read surface (windows, nodes, listing, limits, typed ids) with less code and exactly xa11y's selector behaviour. Rules that always hold: reads never act on the desktop; results are bounded and say when cut; stale ids are rejected, not guessed; password values and text are never returned; the selector `text` attribute does not exist (text stays a returned field). Canonical terms: **provider** (xa11y's backend object), **window**, **node**, **typed id**, **snapshot generation**, **selector**, **capture** (xa11y's bounded subtree read).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Search with an xa11y selector (Priority: P1)

The caller passes a selector string and gets the matching nodes, whatever xa11y's grammar says it means.

**Why this priority**: this is the point of the mission; selector behaviour must be xa11y's, not our copy.

**Independent Test**: on xa11y's mock provider, run selectors across every attribute class and a per-segment `:nth`; run an invalid one.

**Acceptance Scenarios**:

1. **Given** the mock tree, **When** `button[name="Back"]` is searched, **Then** that node is returned with a typed id.
2. **Given** a selector with `:nth(2)` in a middle segment, **When** searched, **Then** the result equals xa11y's own result for the same string.
3. **Given** `[checked="on"]`, `[enabled="false"]` and `[url^="https://"]`, **When** searched, **Then** they match as xa11y defines.
4. **Given** an invalid selector, **When** searched, **Then** the error message is xa11y's, carried in our error type.
5. **Given** `:state(focused)`, **When** searched, **Then** xa11y's parse error is returned (xa11y has no `:state`); **and given** `[text="x"]`, **Then** it matches nothing (xa11y reads unknown attribute names from raw platform data), so `text` is not a selector attribute of ours.

---

### User Story 2 - List windows and trees through xa11y (Priority: P1)

The caller lists windows, and lists the nodes of windows as a bounded tree.

**Why this priority**: the existing read surface must keep working on the new foundation.

**Independent Test**: mock provider; a tree larger than the caps.

**Acceptance Scenarios**:

1. **Given** the mock provider, **When** windows are listed, **Then** each window has title, app, pid, bounds, focused and state, and a typed id.
2. **Given** limits for depth and node count, **When** a tree is listed, **Then** xa11y's capture bounds it, and `truncated` and `clamped` are reported as before.
3. **Given** a caller asks for fields, **When** nodes are returned, **Then** only the requested fields are present; `text` is a returned field.
4. **Given** the default compact output, **When** serialized, **Then** empty fields are omitted.

---

### User Story 3 - Typed ids and safety still hold (Priority: P1)

Ids carry a snapshot generation; stale ids are rejected; passwords are redacted.

**Why this priority**: safety invariants of the read driver may not weaken.

**Independent Test**: list twice and use an old id; build a password element.

**Acceptance Scenarios**:

1. **Given** ids from generation 1, **When** a new listing starts generation 2 and an old id is used, **Then** a stale-id error is returned.
2. **Given** a password element, **When** its info is requested or it is listed, **Then** value and text are never returned.
3. **Given** an unknown id, **When** requested, **Then** an unknown-id error is returned.

---

### User Story 4 - Same code on the real desktop (Priority: P2)

The same driver runs on the real xa11y provider; read-only desktop tests are marked ignored and run on a machine with a display.

**Why this priority**: proves the thin layer works for real, but needs a display.

**Independent Test**: ignored tests with `DISPLAY=:0`.

**Acceptance Scenarios**:

1. **Given** a desktop session, **When** windows are listed and a selector is searched, **Then** results come back without any action on the desktop.

---

### Edge Cases

- A selector with both quote kinds in a value cannot be written in xa11y's grammar (no escapes): the typed filter builder refuses it.
- A node vanishes between listing and reading: unknown-id error, not a panic.
- No accessibility service or display: a clear unavailable error.
- A search matches more nodes than the cap: the result is cut and `truncated` is set.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Selector passthrough | As a caller, I want my selector string parsed and matched by xa11y so that behaviour is exactly xa11y's. | High | Open |
| FR-002 | Errors from xa11y | As a caller, I want an invalid selector to fail with xa11y's message so that errors match its documentation. | High | Open |
| FR-003 | No `text` selector | As a caller, I want `text` not to be a selector attribute so that selectors run unchanged on any xa11y backend; `text` stays a returned field. | Medium | Open |
| FR-004 | Windows through the provider | As a caller, I want windows listed and described from xa11y's provider so that no own backend trait is needed. | High | Open |
| FR-005 | Trees through xa11y capture | As a caller, I want listed trees bounded by xa11y's capture with our caps applied and `truncated`/`clamped` reported. | High | Open |
| FR-006 | Typed ids and stale rule | As a caller, I want typed ids with a snapshot generation, rejected when stale or unknown, exactly as before. | High | Open |
| FR-007 | Redaction | As a caller, I want password values and text never returned. | High | Open |
| FR-008 | Typed filter builder | As a caller, I want an optional typed filter that only builds a selector string so that code can compose queries safely. | Low | Open |
| FR-009 | Mock-based tests | As the maintainer, I want the gate tests to run on xa11y's mock provider, with real-desktop tests ignored. | High | Open |
| FR-010 | Own grammar code removed | As the maintainer, I want the own parser, matcher, fake backend and backend trait removed so that the layer is thin. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Thin layer | The crate's non-test source is at most 1000 lines (it was about 2200 including tests) and contains no selector grammar code. | Maintainability | High | Open |
| NFR-002 | Bounded reads | A search or listing never returns more than the hard caps (nodes, depth, bytes); a cut result sets `truncated` in 100% of cases. | Reliability | High | Open |
| NFR-003 | Read only | 0 operations in the crate change desktop state. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | xa11y pinned | xa11y is a normal dependency with the exact pin `=0.16.1`; its `test-support` feature is used only by tests. No other new dependency. | Technical | High | Open |
| C-002 | Quality gate | `make quality-gate` passes; tests that drive the real desktop are `#[ignore]` and excluded. | Technical | High | Open |
| C-003 | No unwrap | No `unwrap`/`expect` outside tests, enforced by clippy. | Technical | High | Open |
| C-004 | Read only | No new way to act; actions are the actions epic. | Business | High | Open |
| C-005 | Epic 4 untouched | The branch `feat/driver-a11y-actions` and its mission are not changed by this mission. | Business | High | Open |

### Key Entities

- **Provider**: xa11y's backend object (`Arc<dyn Provider>`), real or mock.
- **Typed id**: window or node id with a snapshot generation.
- **Driver**: the thin wrapper that issues ids, applies caps, shapes results and redacts.

## Assumptions

- The global snapshot generation stays (per-window generation is a v2 ticket, hf-y0w.10).
- Returning current values with listings is a v2 ticket (hf-y0w.9), not in scope.
- The public API of the old crate (`A11yBackend`, `FakeBackend`, `Selector`, `parse_selector`, `SelectorError`) is removed on purpose; the actions mission will rebase onto the new API.
- xa11y's selector limit pushdown is not used in this mission: a search returns xa11y's full match list and our caps cut it. Pushing limits down is a v1 ticket (hf-y0w.11); the unused visit cap constant was removed.
- Known limit: selectors match xa11y's raw value, so a value selector can probe a password field bit by bit. Fix is v1 ticket hf-y0w.12 and must land before read tools are exposed through MCP.

## Success Criteria

- **SC-001**: Every selector form in the xa11y 0.16.1 grammar documentation that the mock tree can exercise returns the same nodes through the driver as through xa11y directly (tests compare both).
- **SC-002**: The crate has no selector grammar code (a search of the source finds no parser) and its non-test source is at most 1000 lines.
- **SC-003**: `make quality-gate` passes.
- **SC-004**: The ignored real-desktop tests pass on this machine with `DISPLAY=:0` and no click or typing.
