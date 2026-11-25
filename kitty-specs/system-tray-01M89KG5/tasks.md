# Tasks: System tray

Mission `system-tray-01M89KG5`. Branch `feat/system-tray` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Tray entries from the menu model (test first) | WP01 | |
| T002 | Entry id to MenuAction | WP01 | |
| T003 | Tray channel (sender and receiver) | WP01 | |
| T004 | Export and gate | WP01 | |
| T005 | Cargo wiring: cfg dependency, check-cfg | WP02 | |
| T006 | Backend with tray-icon (ksni) | WP02 | |
| T007 | Wiring into the window app and fallback | WP02 | |
| T008 | Docs, manual check, gate with and without the cfg | WP02 | |

## Work Packages

### WP01 – Toolkit-neutral tray glue (priority P1)
- Goal: entries, id lookup and channel, unit-tested in the gate (FR-001, FR-002, FR-004, FR-007, NFR-004).
- Included subtasks: T001 T002 T003 T004
- Prompt: `tasks/WP01-tray-glue.md`
- Dependencies: none. Risks: the entry list must come from `menu_items()`.

### WP02 – Tray backend, wiring and docs (priority P1)
- Goal: the icon behind `--cfg hf_tray`, wired into the app with a safe fallback, and docs (FR-001 to FR-006, FR-008, NFR-001 to NFR-003, C-001).
- Included subtasks: T005 T006 T007 T008
- Prompt: `tasks/WP02-tray-backend.md`
- Dependencies: WP01. Risks: the cfg must keep `tray-icon` out of a normal build; GNOME needs an extension to show the icon.

## Dependencies and parallelism

WP01 then WP02; sequential on purpose (WP02 uses the glue).

## MVP scope

Both packages are required for the ticket's acceptance criteria.
