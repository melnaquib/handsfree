# Tasks: Highlight overlay

Mission `highlight-overlay-01M96A92`. Branch `feat/highlight-overlay` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | `session_support` verdict and `check` input validation (tests first) | WP01 | |
| T002 | `viewport_builder` from a rectangle (tests first) | WP01 | |
| T003 | `HighlightApp`, `highlight_window`, `highlight_supported`, exports | WP01 | |
| T004 | `Command::Highlight`, parsing and `main.rs` wiring (tests first) | WP02 | |
| T005 | Docs: gui.md platform note, help page, spike status | WP02 | |

## Work Packages

### WP01 - Overlay window and pure logic in hf-gui (priority P1)
- Goal: FR-001 to FR-005, FR-007, NFR-001, NFR-002.
- Included subtasks: T001 T002 T003
- Prompt: `tasks/WP01-overlay-window.md`
- Dependencies: none. Risks: the window itself cannot be run here.

### WP02 - CLI entry and docs (priority P2)
- Goal: FR-006, FR-008.
- Included subtasks: T004 T005
- Prompt: `tasks/WP02-cli-and-docs.md`
- Dependencies: WP01. Risks: `Command` loses `Eq`; touch shared files minimally.

## Dependencies and parallelism

WP01 then WP02; sequential on purpose.

## MVP scope

Both packages are needed for the acceptance criteria and for running it on a real desktop.
