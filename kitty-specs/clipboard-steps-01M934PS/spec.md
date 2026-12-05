# Mission Specification: Clipboard steps, copy and paste

**Mission Branch**: `feat/clipboard-steps`  
**Created**: 2026-12-05  
**Status**: Draft  
**Input**: User description: "Driver steps for the clipboard using the arboard crate: copy (set clipboard text) and paste (put text on the clipboard and send the paste keys), with the previous clipboard contents restored afterwards. Steps are step_act and go through the approval flow. Bead hf-vfj.9."

## Domain Language

- **Step**: a driver method tagged `step_read` or `step_act`. It takes one `<Step>StepInput` struct and returns a `<Step>StepOutput`.
- **Clipboard**: the system clipboard selection that holds text (on Linux, the one pasted with the paste key chord, not the primary selection).
- **Previous contents**: the text the clipboard held just before `clipboard_paste` replaced it.
- **Paste chord**: the key combination an app treats as "paste", sent to the focused element.
- **Restore**: put the previous contents back on the clipboard after the paste.
- **Approval flow**: the check that an act step passes before it runs (see `docs/security/permissions.md`).
- **Avoid**: "read" for a step that returns clipboard text (no such step exists here); "arg" and "parameter" as synonyms for argument.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Set the clipboard text (Priority: P1)

A plan author or MCP caller wants some text on the clipboard so that the human, or a later step, can paste it. They call `clipboard_copy` with the text.

**Why this priority**: it is the smallest useful step and the base of the paste step.

**Independent Test**: call `clipboard_copy` with a text, then read the clipboard with a test helper and compare.

**Acceptance Scenarios**:

1. **Given** an approved call, **When** `clipboard_copy` gets the text `hello`, **Then** the clipboard holds exactly `hello` and the step returns `dispatched: true`.
2. **Given** an empty text, **When** `clipboard_copy` runs, **Then** the clipboard is set to the empty text.
3. **Given** a call that is not approved, **When** `clipboard_copy` is requested, **Then** the clipboard is not changed.

---

### User Story 2 - Paste text into the focused element (Priority: P1)

A caller wants to put a long or special text into an app, faster and more reliably than typing it key by key. They focus the element and call `clipboard_paste` with the text. The step puts the text on the clipboard, sends the paste chord, and puts the user's previous clipboard contents back.

**Why this priority**: this is the reason for the mission; `type_text` is slow and loses characters in some apps.

**Independent Test**: focus a text field of a test app that holds `before` on the clipboard, call `clipboard_paste` with `hello`, then check the field and the clipboard.

**Acceptance Scenarios**:

1. **Given** a focused text field and the clipboard holding `before`, **When** `clipboard_paste` gets `hello`, **Then** the field receives `hello` and, after the step returns, the clipboard holds `before` again.
2. **Given** the clipboard holds no text (empty or an image), **When** `clipboard_paste` runs, **Then** nothing is restored over it and the step still pastes the text.
3. **Given** the clipboard was changed by another program during the paste, **When** the step would restore, **Then** it does not overwrite the newer contents.
4. **Given** the paste chord could not be sent, **When** the step fails, **Then** the previous contents are restored and the error says that no paste was made.

---

### User Story 3 - A clear answer when the clipboard is not available (Priority: P2)

The caller runs on a session where the clipboard cannot be set (for example GNOME on Wayland, which has no data-control protocol, or a session with no display). The step reports why instead of hanging or silently doing nothing.

**Why this priority**: callers are agents; a precise error lets them choose another step such as `type_text`.

**Independent Test**: run both steps with no display or clipboard backend and read the error.

**Acceptance Scenarios**:

1. **Given** no clipboard backend, **When** either step runs, **Then** it returns a `Failed` error whose message names the cause, within 5 seconds.
2. **Given** a Wayland session without a data-control protocol, **When** `clipboard_copy` runs, **Then** it returns the same kind of error and the limit is described in the docs.

---

### User Story 4 - The steps go through approval and are listed correctly (Priority: P2)

An owner wants to be sure the clipboard steps cannot run without approval, and that MCP clients see them as act steps.

**Why this priority**: an unapproved action is the costliest failure (project charter).

**Independent Test**: read the tool list and the annotations; run a plan with approval denied.

**Acceptance Scenarios**:

1. **Given** the driver tool list, **When** a client reads it, **Then** `a11y_clipboard_copy` and `a11y_clipboard_paste` are present with `read_only` false.
2. **Given** approval is denied, **When** either step is requested, **Then** neither the clipboard nor the focused element changes.

---

### Edge Cases

- Text with newlines, tabs, non-ASCII characters and emoji: it reaches the clipboard unchanged (byte for byte).
- Text over the size limit (NFR-003): the step is rejected as an invalid argument before the clipboard is touched.
- The previous contents are not text (an image or files): they are not restored in this mission; the step reports `restored: false` (see Assumptions).
- The previous contents cannot be read: the step proceeds, does not restore, and reports `restored: false`.
- Restore itself fails: the step still returns success for the paste, with `restored: false`, and the failure is logged.
- No element has focus: the chord goes nowhere useful; the step returns `dispatched: true` only for the chord, and does not claim the text arrived (the step cannot see it).
- Terminals: the plain paste chord may not paste there (see the deferred question on the chord).
- Two clipboard steps run at the same time: they are serialised, so one step's restore never undoes another's write.
- The caller cancels or the timeout fires mid-step: the previous contents are still restored.
- Clipboard managers that keep a history will record the pasted text; this is documented, not prevented.

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | User Story | Priority | Status |
|----|-------|------------|----------|--------|
| FR-001 | clipboard_copy step | As a caller, I want a step `clipboard_copy` that takes `text` and sets the clipboard text so that I or a later step can paste it. | High | Open |
| FR-002 | clipboard_paste step | As a caller, I want a step `clipboard_paste` that takes `text`, puts it on the clipboard, sends the paste chord to the focused element and restores the previous contents so that I can enter long text fast. | High | Open |
| FR-003 | Act steps | As an owner, I want both steps tagged `step_act`, never `step_read`, so that they go through the approval flow. | High | Open |
| FR-004 | Input and output structs | As a driver author, I want `ClipboardCopyStepInput`, `ClipboardCopyStepOutput`, `ClipboardPasteStepInput` and `ClipboardPasteStepOutput` tagged `step_act_input` and `step_act_output`, with no hand-written `OrExpr` and no hand-written `run_cxt` beyond the pattern the other a11y steps use at the time. | High | Open |
| FR-005 | Paste output | As a caller, I want `clipboard_paste` to return `dispatched` (the chord was sent) and `restored` (the previous text is back, or there was none to restore) so that I know what happened. | Medium | Open |
| FR-006 | Restore only if unchanged | As a user, I want the restore to happen only if the clipboard still holds the text the step put there, so that a newer copy is never lost. | High | Open |
| FR-007 | Restore on failure | As a user, I want the previous contents restored when the chord fails or the step is cancelled or times out. | High | Open |
| FR-008 | Restore delay | As a caller, I want the step to wait before restoring so that the target app has read the clipboard; the wait grows with the text length and has a minimum and a maximum. | Medium | Open |
| FR-009 | Serialised access | As a user, I want clipboard steps to run one at a time per driver so that restores do not collide. | Medium | Open |
| FR-010 | Clear errors | As an agent caller, I want a missing backend or a refused write to give a `Failed` error that names the cause, not a hang. | High | Open |
| FR-011 | Plan hints | As a plan runner, I want `clipboard_paste` marked `changes_ui`, `uses_input` and `needs_focus`, and `clipboard_copy` marked `changes_ui` false, `uses_input` false and `needs_focus` false, so that the runner schedules them correctly. | Medium | Open |
| FR-012 | Sensitive text kept out of logs | As an owner, I want the clipboard text never written to logs or tool descriptions, only its length. | High | Open |
| FR-013 | Platform limits documented | As a reader, I want `docs/drivers/a11y` and the step docs to list what works where (X11, Wayland with data-control, GNOME on Wayland, macOS, Windows) so that failures are expected. | Medium | Open |
| FR-014 | Docs updated | As a reader, I want the new steps added to the driver docs, `docs/tech-stack/README.md` (arboard row) and `docs/security/permissions.md` (a clipboard row, subject to the deferred question). | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|-------|-------------|----------|----------|--------|
| NFR-001 | Latency | `clipboard_copy` returns within 500 ms on a working backend; `clipboard_paste` returns within the restore delay plus 500 ms. | Performance | Medium | Open |
| NFR-002 | Failure speed | A missing or refusing backend gives an error within 5 seconds in 100% of the tested cases. | Reliability | High | Open |
| NFR-003 | Size limit | Text up to 1 MiB (provisional, see the deferred question) is accepted; larger text is rejected before the clipboard is touched in 100% of the tested cases. | Safety | Medium | Open |
| NFR-004 | No regression | All existing tests of `hf-core`, `hf-driver`, `hf-driver-macros` and `hf-driver-a11y` pass; the new steps add tests for every acceptance scenario that can run without a display. | Reliability | High | Open |
| NFR-005 | Restore fidelity | In the tests, the previous text is restored byte for byte in 100% of the cases where the clipboard was unchanged by others. | Reliability | High | Open |
| NFR-006 | Privacy | Zero occurrences of the clipboard text in log output and in the tool description, checked by a test. | Security | High | Open |
| NFR-007 | Testability | The platform clipboard sits behind a trait so tests use an in-memory fake; no test touches the real clipboard of the developer. | Maintainability | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|-------|------------|----------|----------|--------|
| C-001 | No OrExpr | Step signatures use plain types (`String`); mission `step-args-or-expr` (bead hf-coy.4) converts all step arguments to `OrExpr` later through the `step_input` macro. | Technical | High | Open |
| C-002 | arboard | The clipboard is reached through the `arboard` crate, version pinned in the workspace, with its platform-specific code kept inside that crate. | Technical | High | Open |
| C-003 | Home crate | The steps live in `hf-driver-a11y`; no new crate and no change to `hf-gui`. | Scope | High | Open |
| C-004 | No read step | No step returns clipboard text to the caller (privacy). | Scope | High | Open |
| C-005 | No workaround | Limits of a platform (GNOME on Wayland has no data-control protocol) are documented, not worked around with portals or external tools such as `wl-copy`. | Scope | High | Open |
| C-006 | Branch | The work lands on `feat/clipboard-steps`, based on `main`; the owner merges it locally. | Process | Medium | Open |
| C-007 | Key input | Sending the paste chord reuses the key input of bead hf-vfj.4; this mission adds no second input path. | Technical | High | Open |

### Key Entities

- **ClipboardCopyStepInput**: `text`, plus `run_cxt` as the other steps do.
- **ClipboardCopyStepOutput**: `dispatched`.
- **ClipboardPasteStepInput**: `text`, plus `run_cxt`.
- **ClipboardPasteStepOutput**: `dispatched`, `restored`.
- **Clipboard backend trait**: get text, set text; one arboard implementation and one in-memory fake.

## Assumptions

1. Two steps only: `clipboard_copy` and `clipboard_paste`. (Decision: resolved.)
2. Both are `#[step_act]` and go through the approval flow, with the act defaults of `docs/drivers/step-macros.md` except the hints in FR-011. (Decision: resolved.)
3. The steps live in `hf-driver-a11y`, because no doc names another home and the driver already holds `type_text` and `launch_program`. (Decision: resolved.)
4. A read-clipboard step is out of scope for privacy and is a follow-up bead. (Decision: resolved.)
5. `clipboard_paste` restores the previous contents. (Decision: resolved.)
6. Only text is saved and restored; images and files on the clipboard are not preserved and the step reports `restored: false`. Guessed from "text" in the bead.
7. The clipboard of the `Clipboard` kind is used, not the Linux primary selection.
8. The restore delay design (a minimum, a rate per character, a maximum, and restore only if the clipboard still holds our text) follows the pattern of similar tools; the exact numbers are a planning decision.
9. Wayland without data-control (GNOME) is documented as a limit and reported as an error; no workaround. (Decision: resolved.)
10. On Linux the clipboard text is only kept while the owning process runs, so the driver process keeps the clipboard owner alive until the restore is done.
11. `Unsupported` and `Failed` are the existing `StepError` kinds; no new error kind is added.
12. The paste chord and permission row are open questions (see below); until they are answered, the plan may assume Ctrl+V sent through the key input of hf-vfj.4.

## Open Questions for the Owner

1. [NEEDS CLARIFICATION: paste chord] <!-- decision_id: 01M934S4H0C5T6AJE3B4HCJDHX --> How does `clipboard_paste` send the paste chord, and which one? It depends on the key step of hf-vfj.4, which is not built yet. Terminals need Ctrl+Shift+V. Options: Ctrl+V only; Ctrl+V with an optional `chord` argument; detect terminals from the focused window. (Decision `01M934S4H0C5T6AJE3B4HCJDHX`, deferred.)
2. [NEEDS CLARIFICATION: permission row] <!-- decision_id: 01M934S663Z1DGX8G0WF93GEGH --> Do the clipboard steps get their own row in `docs/security/permissions.md` (default deny, confirm, log), and does the approval dialog show the text or only its length? The text may be a secret; the user needs to know what is pasted. (Decision `01M934S663Z1DGX8G0WF93GEGH`, deferred.)
3. [NEEDS CLARIFICATION: size limit] <!-- decision_id: 01M934S7T1Z9H7EH4DFY3DZGWK --> What is the maximum text size? The spec assumes 1 MiB provisionally. (Decision `01M934S7T1Z9H7EH4DFY3DZGWK`, deferred.)

## Follow-ups (not in this mission)

- A read-clipboard step, with its own approval design.
- Saving and restoring non-text clipboard contents (images, files).
- A workaround for compositors without data-control.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of the acceptance scenarios that need no display pass in the test suite with the in-memory clipboard fake.
- **SC-002**: `clipboard_paste` leaves the clipboard with its previous text in 100% of the unchanged-clipboard test cases, including after a failed chord and after a timeout.
- **SC-003**: Both steps are listed as act steps (`read_only` false) and neither runs when approval is denied, in 100% of the tested cases.
- **SC-004**: A missing backend gives a named error within 5 seconds in 100% of the tested cases, with no hang.
- **SC-005**: Zero occurrences of the clipboard text in logs and tool descriptions.
- **SC-006**: Zero `OrExpr` mentions in the new step signatures and bodies.
