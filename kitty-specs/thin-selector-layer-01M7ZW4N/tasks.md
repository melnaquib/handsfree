# Tasks: Thin selector layer over xa11y

Mission `thin-selector-layer-01M7ZW4N`. Branch `feat/thin-selector-layer`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | WP |
|----|----|
| T001 | WP01 |
| T002 | WP01 |
| T003 | WP01 |
| T004 | WP01 |
| T005 | WP01 |
| T006 | WP02 |
| T007 | WP02 |
| T008 | WP02 |
| T009 | WP02 |
| T010 | WP03 |
| T011 | WP03 |
| T012 | WP03 |
| T013 | WP03 |
| T014 | WP04 |
| T015 | WP04 |
| T016 | WP04 |
| T017 | WP04 |
| T018 | WP05 |
| T019 | WP05 |
| T020 | WP05 |
| T021 | WP05 |

## Work Packages

### WP01 – Foundation: xa11y dependency, errors, driver skeleton, id table, windows (priority P1)
- Included subtasks: T001 T002 T003 T004 T005
- Prompt: `tasks/WP01-foundation-provider-driver-windows.md`
- Dependencies: none

### WP02 – Node info by id, shaping and redaction (priority P1)
- Included subtasks: T006 T007 T008 T009
- Prompt: `tasks/WP02-node-info-shaping-redaction.md`
- Dependencies: WP01

### WP03 – Selector search through xa11y Locator; typed filter builder; own parser removed (priority P1)
- Included subtasks: T010 T011 T012 T013
- Prompt: `tasks/WP03-selector-search-and-filter-builder.md`
- Dependencies: WP02

### WP04 – Tree listing through xa11y capture, with caps (priority P1)
- Included subtasks: T014 T015 T016 T017
- Prompt: `tasks/WP04-tree-listing-through-capture.md`
- Dependencies: WP03

### WP05 – Real-desktop ignored tests, docs, run on this machine (priority P1)
- Included subtasks: T018 T019 T020 T021
- Prompt: `tasks/WP05-real-desktop-tests-docs-run.md`
- Dependencies: WP04
