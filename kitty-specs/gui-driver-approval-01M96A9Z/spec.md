# Mission Specification: Driver approval through the GUI

**Mission Branch**: `feat/gui-driver-approval`
**Created**: 2026-12-06
**Status**: Draft
**Input**: Beads ticket hf-kkz.11 "Wire hf_gui::ask and confirm into the driver approval flow". The ticket text is older than the code (it names an `Approver` and approve, handoff and checkpoint steps; neither exists now). This spec follows the code.

## Intent Summary

`hf_gui::ask` and `hf_gui::confirm` are native message boxes that nothing calls. The driver library already has the approval hooks: `Driver::sequence_approval`, `begin_plan`, `before_call`, `end_plan`, the `ApprovalMode` values (`none`, `at_start`, `per_step_act`, `per_step`) and the steps `user_confirm` and `user_notify`, which only answer "unsupported". This mission connects them. The driver crates must not depend on the GUI crate, so `hf-driver` gets plain functions the host installs once (a confirm function and a notify function); the app installs the `hf_gui` functions. Everything not explicitly approved is denied: no installed dialog, a closed box, a No and a timeout are all a denial. Only the human answers; no step output, argument or model input can produce a yes.

Scenarios:
- A plan with an acting step starts under the default mode `at_start`; one box lists the steps and asks Yes or No; No stops the plan before any step runs.
- A plan step `user_confirm` asks the human a question and returns `confirmed`; `user_notify` shows a message and returns `acknowledged`.
- A headless run (no dialogs installed) with a plan that acts is denied, never silently allowed.

Not in this mission: asking before each single step (`per_step`, `per_step_act` need the step policy, which does not exist yet; they get the same whole-plan approval as a floor); the Run engine; an MCP tool for plans; any new dependency.

## Domain Language

- **Dialog hook**: a plain function the host installs so `hf-driver` can ask the human. Not a struct, not a trait.
- **Plan approval**: the one question asked in `begin_plan` for a plan that contains an act step.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The human approves a plan before it acts (Priority: P1)

**Why this priority**: charter safety: anything that acts needs an approval path the model cannot self-approve.

**Independent Test**: install fake dialog functions, run a sequence, see whether steps ran.

**Acceptance Scenarios**:

1. **Given** the mode is `at_start` and the plan has an act step, **When** the sequence starts, **Then** the confirm function is asked once, with the step names, before any step runs.
2. **Given** the human answers No, **When** the plan starts, **Then** no step runs and the error says the plan was denied.
3. **Given** no dialog functions are installed, **When** a plan with an act step starts in any mode but `none`, **Then** it is denied.
4. **Given** the mode is `none` or the plan has only read steps, **When** the plan starts, **Then** nothing is asked.

### User Story 2 - A plan talks to the human (Priority: P2)

**Acceptance Scenarios**:

1. **Given** dialogs are installed, **When** `user_confirm` runs, **Then** its `confirmed` is true only for an explicit Yes; No and a timeout give false.
2. **Given** dialogs are installed, **When** `user_notify` runs, **Then** `acknowledged` is true once the person pressed OK, and false after a timeout.
3. **Given** no dialogs are installed, **When** either step runs, **Then** `confirmed` and `acknowledged` are false (not an error, not a yes).

### User Story 3 - The app installs the real dialogs (Priority: P2)

**Acceptance Scenarios**:

1. **Given** handsfree is built with the GUI and the tray starts, **When** the GUI starts, **Then** the `hf_gui` dialogs are installed in the driver library.
2. **Given** the GUI is disabled or absent, **When** a plan acts, **Then** it is denied (nothing installed).

### Edge Cases

- A box closed with the window button is not a yes.
- A timeout does not close the box on screen (rfd limit); its late answer is ignored. rfd has no default button, so neither answer is preselected.
- Installing twice keeps the first installation and reports it.
- The plan question names steps only, never arguments (they may carry text to type or a password).

## Requirements *(mandatory)*

### Functional Requirements

| ID | Title | Requirement | Priority | Status |
|----|----|----|----|----|
| FR-001 | Dialog hook | As a host, I want to install a confirm function and a notify function once in `hf-driver`, so the driver library can ask the human without depending on the GUI crate. | High | Open |
| FR-002 | Default deny | As a user, I want `confirm` and `notify` to answer false when nothing is installed, so a missing GUI never grants anything. | High | Open |
| FR-003 | Plan approval | As a user, I want a plan with at least one act step to ask me once before it starts, unless its mode is `none`, so nothing acts unapproved. | High | Open |
| FR-004 | Plan denial | As a user, I want a plan I did not approve to stop before any step runs and end with a denial error. | High | Open |
| FR-005 | Accessibility driver uses it | As a user, I want the accessibility driver's `begin_plan` to ask through the hook. | High | Open |
| FR-006 | user_confirm | As a plan author, I want `user_confirm` to ask a Yes/No question and report `confirmed`. | High | Open |
| FR-007 | user_notify | As a plan author, I want `user_notify` to show a message and report `acknowledged`. | Medium | Open |
| FR-008 | App install | As a user, I want the app to install the `hf_gui` dialogs when the GUI starts. | High | Open |
| FR-009 | Help | As a user, I want the help page to describe the approval dialog and its limits. | Medium | Open |

### Non-Functional Requirements

| ID | Title | Requirement | Category | Priority | Status |
|----|----|----|----|----|----|
| NFR-001 | No GUI dependency | `hf-driver` and `hf-driver-a11y` have 0 dependencies on `hf-gui` or `rfd`. | Architecture | High | Open |
| NFR-002 | Headless tests | 100% of new tests run without a display. | Reliability | High | Open |
| NFR-003 | No leaks | The plan question contains 0 argument values; only step names. | Security | High | Open |

### Constraints

| ID | Title | Constraint | Category | Priority | Status |
|----|----|----|----|----|----|
| C-001 | No new dependency | No new crate; only the standard library and existing workspace crates. | Technical | High | Open |
| C-002 | Plain functions | No approver struct, no trait for one implementation (docs/tech-stack/gui.md). | Technical | High | Open |
| C-003 | No OrExpr | `OrExpr` is not used. | Technical | Medium | Open |

## Assumptions

- Steps are synchronous, so a dialog blocks the calling thread until answered; acceptable because the human is the bottleneck by design.
- The plan question has no timeout (waits for the person); `user_confirm` and `user_notify` take `timeout_ms` from their input.
- `per_step_act` and `per_step` are at least as strict as `at_start`; until the step policy exists they ask the same single plan question.
- Dialogs are installed by the GUI launcher, so a build or run without the GUI denies acting plans.

## Success Criteria *(mandatory)*

- **SC-001**: Yes, No, nothing-installed and mode `none` paths give the expected result in 100% of tests.
- **SC-002**: A denied plan runs 0 steps.
- **SC-003**: `cargo clippy` and `cargo test` of the touched crates pass without a display.
