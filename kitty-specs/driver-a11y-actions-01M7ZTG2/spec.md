# Mission Specification: Driver a11y: actions

**Mission Branch**: `feat/driver-a11y-actions` (cut from `feat/driver-a11y-read`; the mission merges into this branch, which the owner later merges on)  
**Created**: 2026-11-21  
**Status**: Draft  
**Input**: Beads tickets hf-vfj.1, .2, .3, .5, .6 (epic hf-vfj "Driver a11y: actions"); scope in docs/drivers/a11y/README.md. hf-vfj.4 (mouse, key, scroll) is not in this mission.

## Intent Summary

After looking at the desktop (epic hf-y0w), an AI client or the run engine must be able to act on it: focus a window or element, invoke an action, set a value, click, type text, launch an app or open a file, and ask a human for approval. This mission adds the action side of the accessibility driver in the existing crate `hf-driver-a11y`, as a thin layer: the driver acts directly on the xa11y elements behind its ids, over an xa11y `Provider`, and tests use xa11y's mock provider. Primary actor: a caller of the driver (step engine, MCP tools, later). Trigger: an action call. Outcome: a result that says what was dispatched and what was verified. Rules that always hold: every action goes through one enforcement path (validation, default deny, approval where policy requires it, audit record); ids from a stale or foreign snapshot are refused, never guessed; nothing is sent when focus cannot be verified; the model cannot approve its own request; no shell is ever run. Canonical terms: **action**, **dispatched** (sent to the platform), **verified** (read back and confirmed), **policy** (what is allowed, denied or needs approval), **approver** (the human side of an approval), **audit record**.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Focus, invoke, set value, click (Priority: P1)

The caller focuses a window or element by typed id, invokes a named accessibility action, sets a value, or clicks an element, and learns exactly what happened.

**Why this priority**: the core of acting on a desktop.

**Independent Test**: with xa11y's mock provider, act on known, stale and foreign ids.

**Acceptance Scenarios**:

1. **Given** a window id, **When** focus is requested, **Then** the window is focused and the result says `verified: true` only after reading focus back.
2. **Given** focus cannot be verified, **When** an action that needs focus is requested, **Then** nothing is sent and an error says so.
3. **Given** a button node with an `press` action, **When** click is requested, **Then** the accessibility action is invoked (no pointer input) and the result says dispatched.
4. **Given** an editable node, **When** set value is requested, **Then** the value is read back; a mismatch is reported as `verified: false`.
5. **Given** a password node, **When** set value is requested, **Then** it is dispatched but reported `verified: unverifiable`, and the value is never echoed.
6. **Given** an id from an older snapshot or from another app, **When** any action is requested, **Then** it is refused as stale or foreign and nothing is sent.

---

### User Story 2 - Typing (Priority: P1)

The caller types literal text into an element or the focused field.

**Why this priority**: most forms need it.

**Independent Test**: mock provider; text into editable, password and non-editable nodes; over-length text.

**Acceptance Scenarios**:

1. **Given** an editable node, **When** text is typed, **Then** the text is entered at the caret and read back when the platform allows; the result separates dispatched from verified.
2. **Given** a password field, **When** text is typed, **Then** it needs approval, is never echoed or logged, and is reported unverifiable.
3. **Given** text longer than the cap (4096 characters), **When** typed, **Then** it is refused before anything is sent.

---

### User Story 3 - Approval steps (Priority: P1)

A macro can contain approve, handoff and checkpoint steps that ask a human. Only the human can grant. Policy approvals stay required even if the model leaves the step out.

**Why this priority**: the safety rule of the project: an unapproved action is the costliest failure.

**Independent Test**: a scripted approver (grant, deny, timeout) and a policy that requires approval.

**Acceptance Scenarios**:

1. **Given** a policy that needs approval for typing into a password field, **When** the model calls type without an approve step, **Then** the driver still asks the approver.
2. **Given** the approver denies or does not answer within 120 seconds, **When** the action was requested, **Then** nothing is sent and the result says denied or timed out.
3. **Given** the model calls an approve step, **When** no human grants, **Then** the step never succeeds; there is no code path where a model-supplied value grants.
4. **Given** handoff and checkpoint steps, **When** called, **Then** the human sees the message and kind, and the run continues only on the human's answer.

---

### User Story 4 - Launch and open (Priority: P2)

The caller launches an app or opens a file or URL with its default handler.

**Why this priority**: lets a run start from nothing.

**Independent Test**: a harmless real program (`true`, `touch`); default policy.

**Acceptance Scenarios**:

1. **Given** default policy, **When** launch or open is requested, **Then** it needs approval before anything starts.
2. **Given** approval, **When** a program is launched, **Then** it is started directly (no shell, arguments passed as separate values) and the result names the pid.
3. **Given** a command line with shell metacharacters, **When** launched, **Then** they are passed as literal arguments and never interpreted.

### Edge Cases

- No accessibility service or no display: actions return "unavailable", not a hang.
- Element closed between read and action: stale or unknown error.
- The platform lacks a capability (for example set value): "unsupported" for that call.
- Approver missing (headless run): policy that needs approval denies.
- Typed text that contains secrets: never written to the audit record for password fields.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | One driver, read and act steps | As a maintainer, I want one `A11yDriver` whose steps are registered as read steps or act steps, so that every mutating call is an act step that runs through the single enforcement path (`A11yDriver::execute`) and a read step can only look. The driver sits directly on the xa11y `Provider`; there is no backend trait of our own and no separate acting type. | High | Open |
| FR-002 | Focus | As a caller, I want to focus a window or node by typed id, verified by readback, so that later input goes where intended (hf-vfj.1). | High | Open |
| FR-003 | Invoke, set value, click | As a caller, I want to invoke a named accessibility action, set a value, and click a node by typed id, preferring the accessibility action over pointer input (hf-vfj.2). | High | Open |
| FR-004 | Typing | As a caller, I want to type literal text into a node or the focused field with a length cap (hf-vfj.3). | High | Open |
| FR-005 | Launch and open | As a caller, I want to launch a program (no shell) or open a file or URL with its default handler (hf-vfj.5). | Medium | Open |
| FR-006 | Approval steps | As a user, I want approve, handoff and checkpoint steps to ask me through an approver, with policy approvals enforced even when the model omits the step (hf-vfj.6). | High | Open |
| FR-007 | One enforcement path | As a user, I want every action to pass validation, default-deny policy, approval where required, and an audit record, through one function. | High | Open |
| FR-008 | Honest result | As a caller, I want each result to separate `dispatched` from `verified` (true, false, unverifiable) so that I never assume success. | High | Open |
| FR-009 | Stale and foreign ids | As a user, I want ids from an older snapshot or another app refused so that actions never hit the wrong element. | High | Open |
| FR-010 | Password handling | As a user, I want password values never echoed or logged, and typing into them to need approval. | High | Open |
| FR-011 | Mock-provider tests | As a maintainer, I want every behaviour tested without a desktop on xa11y's mock provider (plus a small write-through test helper, `tests/common/mod.rs`, so that written values can be read back), so that the gate needs no display. There is no fake backend of our own. | High | Open |
| FR-012 | Real desktop actions | As a user, I want actions on a real desktop through xa11y's `Provider` (press, focus, toggle, select, set value, type text, perform action). xa11y is a normal dependency of the crate; there is no feature flag. | Medium | Open |
| FR-013 | hf-driver crate | As a maintainer, I want the shared driver machinery in a new crate `hf-driver`: steps are plain functions `fn(Option<&str>, serde_json::Value) -> Result<serde_json::Value, StepError>`, or the same with a third parameter `Option<&DriverRunContext>` (the target is optional and the step decides what it means; registration accepts both shapes), and `hf-driver` offers `run_sequence` over the registered steps with `$call[N].path` references and the approval modes `none`, `at_start` (default) and `per_op`, which a call may tighten but not loosen, so that every driver is built the same way. It holds no plan interpreter: a plan is delivered to the driver as is and the driver executes it. | High | Open |
| FR-014 | Step registration | As a maintainer, I want the macros `step_read!` and `step_act!` to register a function as a step by name (default: the function name; optional rename) into two separate maps, read and act, on a generic driver that also holds its description, so that boilerplate stays small. A name registered twice, in one map or across both, is a construction error. | High | Open |
| FR-015 | Driver caps | As a caller, I want `driver_caps` to list the registered read and act step names and an explicit declaration of the discovery calls the driver supports (not inferred from default implementations), so that I know what a driver can do. | High | Open |
| FR-016 | Discovery and runs | As a maintainer, I want `list_windows` and `search` to be `Driver` methods with default implementations that report "unsupported" (they find things and issue ids; they are not steps), and an overridable `start_run()` that provides the `DriverRunContext` (an empty `ToolSession` by default; the accessibility driver's context carries its provider and id table), so that a driver overrides only what it has. | High | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Default deny | With no policy given, 100% of action calls are denied or ask for approval; none runs silently. | Security | High | Open |
| NFR-002 | No self-approval | 0 code paths let a value supplied by the model grant an approval; only the approver trait's answer does. | Security | High | Open |
| NFR-003 | Audit minimisation | 100% of executed or denied actions write one audit record (action kind, target id, outcome, approval outcome, run id); 0 records contain typed text for password fields, and typed text elsewhere is recorded only by length. | Observability | High | Open |
| NFR-004 | Bounded input | Typed text is capped at 4096 characters; an approval request waits at most 120 seconds, then counts as denied; 120 seconds is the default and the host can set it in its settings (`Policy::with_approval_timeout`) | Reliability | Medium | Open |
| NFR-005 | Gate | `make quality-gate` runs every test except `#[ignore]`d real-desktop ones. | Quality | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | Same crate | Actions live in `hf-driver-a11y` (name approved by the owner); the crate must not depend on `handsfree` or egui. The approval dialog from hf-kkz.6 implements the driver's `Approver` trait inside `handsfree`. | Technical | High | Open |
| C-002 | No new dependency | No crate is added beyond the workspace and `hf-driver` (new crate, name and location set by the owner); `opener` (already a workspace dependency) may be used for files and URLs; programs are started with `std::process::Command` (no shell). There is no standalone crate for starting processes: launch and open are steps of the driver, and opening a file or URL uses the existing `opener` crate | Business | High | Open |
| C-003 | No shell | No function in the driver runs a shell or interprets a command line. | Security | High | Open |
| C-004 | Out of scope | Mouse, key and scroll (hf-vfj.4) need an input crate and the owner's approval; they are not in this mission: not needed now, and not the recommended path to try first (accessibility actions come first) | Business | Medium | Open |
| C-005 | Docs and safety | No unwrap/expect in non-test code; docs/drivers/a11y and docs/help updated. | Technical | High | Open |

### Key Entities

- **Action**: a typed request (focus, invoke, set value, click, type, launch, open, approve, handoff, checkpoint) with a target id.
- **ActionResult**: `dispatched`, `verified` (true, false, unverifiable), reason, optional pid.
- **Policy**: per action kind, allow, ask, or deny; default is ask or deny.
- **Approver**: the human side; answers grant, deny or timeout.
- **AuditRecord**: one entry per action with data minimisation.

## Assumptions

- The run engine and MCP wiring of these actions belong to later epics; this mission delivers the driver API and its tests.
- The real-desktop tests are `#[ignore]`d and run only on the test machine.
- Amendment (thin xa11y layer, after hf-y0w.8): FR-001, FR-011 and FR-012 were reworded. They originally asked for an action trait, an in-memory fake backend and an optional `xa11y` feature backend. The selector rework removed our own backend trait; the driver now acts on xa11y elements directly and xa11y's mock provider replaces the fake. The behaviour the requirements protect (read callers cannot act, no desktop needed in the gate, real-desktop actions) is unchanged.
- Amendment 2026-11-25 (final shape of `hf-driver`): steps are public plain functions `(target, args)` or `(target, args, Option<ctx>)`; no pmcp dependency and no MCP macro in `hf-driver` (a later layer, for example the handeye crate, exposes the registry as MCP tools); `launch` and `open` are ordinary steps (the inner helpers are crate-private); `run_sequence` with `$call[N].path` references; `ApprovalMode` none / at_start / per_op set by policy, a call may only tighten it; each run has its own run id and plan grant; the foreign-id check beyond unissued ids stays the driver's choice (`expect_window` is optional). These come under FR-013 and FR-016.
- Amendment (one driver, `hf-driver`): FR-001 was reworded and FR-013 to FR-016 were added. The owner decided there is one driver per platform: epics 3 (read) and 4 (actions) only split the work. The separate `ActingDriver` type is removed; read and act are two sets of steps of `A11yDriver`, registered with `step_read!` and `step_act!` from the new crate `hf-driver` (name and location set by the owner, approving the new crate). The `Launcher` trait and its fake are removed: launch and open are two functions over `std::process` and `opener`. The guarantee FR-001 protects is kept in another form: only the enforcement path calls a mutating provider method, and read steps are registered in the read map. A plan runner executes a plan; nothing in `hf-driver` interprets plans.
- Wayland focus and input limits are reported as "unsupported" or "unverifiable" and never worked around.
- The approver in `handsfree` is implemented on the existing `ApprovalRequester`; the egui dialog from hf-kkz.6 is reused unchanged.

## Success Criteria *(mandatory)*

- **SC-001**: Every FR is covered by a mock-provider test that passes in `make quality-gate`.
- **SC-002**: In 100% of test cases, an action with a stale or foreign id sends nothing.
- **SC-003**: In 100% of test cases, a policy that needs approval and a denying or silent approver sends nothing.
- **SC-004**: `make quality-gate` passes.
