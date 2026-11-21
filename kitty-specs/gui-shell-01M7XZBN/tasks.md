# Tasks: GUI shell and tray menu model

Mission `gui-shell-01M7XZBN`. Branch `feat/gui-shell` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | gui setting | WP01 | |
| T002 | GuiOutcome | WP01 | |
| T003 | RunConfig.start_gui from settings | WP01 | |
| T004 | run stops on Closed | WP01 | |
| T005 | Gate | WP01 | |
| T006 | Dependencies | WP02 | |
| T007 | Menu model | WP02 | |
| T008 | App | WP02 | |
| T009 | EguiGui launcher | WP02 | |
| T010 | Wire main and process tests | WP02 | |
| T011 | Docs and blocker | WP02 | |
| T012 | Final gate | WP02 | |

## Work Packages

### WP01 – gui.enabled setting, GuiOutcome, run stops on Closed (priority P1)
- Goal: `Settings.gui.enabled`, a `GuiOutcome`, and a run loop that stops when the GUI reports Closed (FR-001, FR-004, FR-005).
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-gui-setting-and-outcome.md`
- Dependencies: none. Risks: - Reviewer: placeholder behaviour is unchanged; a failed GUI still only warns.

### WP02 – Menu model, egui app and launcher, wiring, docs (priority P1)
- Goal: An egui window with a Quit menu, started by the GUI hook on the main thread; docs and process tests updated (FR-002, FR-003, FR-006, NFR-001, NFR-002).
- Included subtasks: T006 T007 T008 T009 T010 T011 T012
- Prompt: `tasks/WP02-egui-window-menu-docs.md`
- Dependencies: WP01. Risks: - eframe trait signature; read the source.
- Reviewer: no test opens a real window in the gate.

## Dependencies and parallelism

WP01 -> WP02. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
