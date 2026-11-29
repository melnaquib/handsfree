# Mission Specification: Driver a11y: read

**Mission Branch**: `feat/driver-a11y-read`  
**Created**: 2026-11-21  
**Status**: Draft  
**Input**: Beads tickets hf-y0w.1 to hf-y0w.5 (epic hf-y0w "Driver a11y: read"); scope in docs/drivers/a11y/README.md.

## Intent Summary

An AI client (through the MCP server, later) or the run engine needs to look at the desktop: which windows exist, what is in them, and what a given element is. This mission adds the read side of the accessibility driver as a new crate, behind a platform-neutral trait. A fake backend makes it testable without a desktop; a backend using xa11y is optional. Primary actor: a caller of the driver (step engine, MCP read tools). Trigger: a read call. Outcome: bounded, compact, typed results. Rules that always hold: reads never act on the desktop; results are bounded and say when cut; stale ids are rejected, not guessed; password values are never returned. Canonical terms: **window**, **node** (an accessibility element), **typed id**, **snapshot generation**, **selector**, **filter**. Hf-y0w.6 (observation steps) depends on the run engine step vocabulary and is not in this mission.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Look at windows and nodes by id (Priority: P1)

The caller asks for the info of known window ids or node ids and gets compact records.

**Why this priority**: every other read builds on identified windows and nodes.

**Independent Test**: with the fake backend, request known and unknown ids.

**Acceptance Scenarios**:

1. **Given** a window id from a listing, **When** its info is requested, **Then** title, app, pid, bounds, focused and state are returned.
2. **Given** a node id, **When** its info is requested, **Then** role, name, value, states, action names, bounds and text are returned, empty fields omitted unless verbose.
3. **Given** an id from an older snapshot or an unknown id, **When** requested, **Then** a clear stale/unknown error is returned and nothing panics.
4. **Given** a password field, **When** its info is requested, **Then** its value is redacted.

---

### User Story 2 - List windows and nodes with limits (Priority: P1)

The caller lists the windows of the desktop, or the nodes of chosen windows as a tree, bounded by depth and node count.

**Why this priority**: the main way to see a screen.

**Independent Test**: fake tree larger than the caps.

**Acceptance Scenarios**:

1. **Given** a tree deeper or larger than the requested limits, **When** listed, **Then** it is cut at the limits and `truncated` is true with counts.
2. **Given** requested limits above the hard caps, **When** listed, **Then** the caps apply and the response says so.
3. **Given** a listing, **When** ids are reused after the tree changed (new generation), **Then** they are rejected as stale.

---

### User Story 3 - Find nodes with a selector or filter (Priority: P2)

The caller lists nodes across the desktop with a typed filter or a CSS-like selector string (xa11y style) and chooses the returned fields.

**Why this priority**: lets a model find a button without reading the whole tree.

**Independent Test**: fake tree; the same query as string and as typed filter gives equal results.

**Acceptance Scenarios**:

1. **Given** `button[name='OK']`, **When** listed, **Then** only matching nodes return.
2. **Given** `group > button`, `window button`, a union, `:nth(2)`, **When** listed, **Then** results follow the stated meaning.
3. **Given** an invalid selector, **When** listed, **Then** an error names the position.
4. **Given** a `fields` list, **When** listed, **Then** only those fields are returned per node.

### Edge Cases

- No accessibility service or no display: reads return an "unavailable" error, not a hang.
- Empty desktop: an empty list, not an error.
- Application closes between listing and info: stale error.
- Backend lacks a capability: "unsupported" for that call.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | Backend trait | As a maintainer, I want a platform-neutral read trait with one backend per platform so that drivers never depend on a platform API. | High | Open |
| FR-002 | Window info | As a caller, I want info for given window ids so that I know title, app, pid, bounds, focus and state. | High | Open |
| FR-003 | Node info | As a caller, I want info for given node ids (role, name, value, states, actions, bounds, text) so that I can read an element. | High | Open |
| FR-004 | List window nodes | As a caller, I want the nodes of given windows as a tree so that I can see a window. | High | Open |
| FR-005 | List nodes by filter | As a caller, I want to list nodes across the desktop by typed filter or selector string so that I find elements without reading everything. | Medium | Open |
| FR-006 | Selector grammar | As a caller, I want the grammar xa11y supports (pinned 0.16.1: role or `*`, `[attr="v"]` with `=`, `^=`, `$=`, `*=` (the last three ignore case), `>`, descendant, union, `:nth(n)`; states and typed values such as numeric, closed-set, `url` and `web_role` are attributes, e.g. `[focused="true"]`; no `:state(x)`, no regex, no escapes), with typed values checked at parse time and errors naming the position. Follow-up hf-y0w.7 aligned this after acceptance. | Medium | Open |
| FR-007 | Field shaping | As a caller, I want a `fields` list and a `verbose` switch so that results stay small. | Medium | Open |
| FR-008 | Limits | As a caller, I want depth, node and byte limits clamped to hard caps with a `truncated` flag so that nothing is cut silently. | High | Open |
| FR-009 | Typed ids | As a caller, I want window and node ids with a snapshot generation so that stale ids are rejected. | High | Open |
| FR-010 | Redaction | As a user, I want password values redacted so that secrets never reach the model. | High | Open |
| FR-011 | Fake backend | As a maintainer, I want an in-memory backend so that every behaviour is tested without a desktop. | High | Open |
| FR-012 | xa11y backend | As a user, I want a Linux backend through xa11y (feature `xa11y`) so that reads work on a real desktop. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Bounded output | Default caps: depth 8, 500 nodes; hard caps: depth 32, 5000 nodes; no response exceeds the byte cap (256 KiB) without `truncated`. | Performance | High | Open |
| NFR-002 | No acting | 0 calls in the read API change desktop state. | Security | High | Open |
| NFR-003 | Linear-time matching | Selector matching is linear in input size per node (no backtracking; no regex in v0); verified by a test with a long selector and a wide tree. | Reliability | Medium | Open |
| NFR-004 | Gate | `make quality-gate` runs every test except `#[ignore]`d real-desktop ones. | Quality | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | New crate | New crate `hf-driver-a11y` (default applied; owner confirms the name at merge) <!-- decision_id: 01M7Z8B71S682DC7ZCPVCPF5CX --> | Business | High | Open |
| C-002 | Dependency | Only `xa11y` (exact pin `=0.16.1`, tech stack row, optional feature) is added beyond the workspace; a regex dependency needs owner approval first, otherwise matching is hand-written. | Business | High | Open |
| C-003 | Grammar | The selector string follows xa11y's grammar (default applied; owner may extend later) <!-- decision_id: 01M7Z8B8GQTVV3BRQNG8RW5ACB --> | Technical | Medium | Open |
| C-004 | Safety | Read only; no unwrap/expect in non-test code; docs/drivers/a11y and docs/help updated. | Technical | High | Open |

### Key Entities

- **WindowId / NodeId**: typed ids carrying a snapshot generation.
- **Node record**: role, name, value, states, actions, bounds, text, children.
- **Filter**: typed query; a selector string compiles to it.
- **Limits**: depth, nodes, bytes; requested, clamped, reported.

## Assumptions

- Observation steps (hf-y0w.6) are out of scope (need run engine).
- The xa11y backend is compiled under feature `xa11y`; its real-desktop tests are `#[ignore]`d and run only on the test machine.
- Wayland compositor window details are best effort; xa11y's window support is used as is.
- MCP wiring of these reads belongs to the MCP Server epic.

## Success Criteria *(mandatory)*

- **SC-001**: Every FR is covered by a fake-backend test that passes in `make quality-gate`.
- **SC-002**: A selector and its equivalent typed filter return identical results in 100% of test cases.
- **SC-003**: A tree larger than the hard caps is always returned truncated with `truncated: true`.
- **SC-004**: `make quality-gate` passes.
