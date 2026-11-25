# Tasks: Driver a11y: read

Mission `driver-a11y-read-01M7Z8AY`. Branch `feat/driver-a11y-read`. Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | WP |
|----|----|
| T001 | WP01 |
| T002 | WP01 |
| T003 | WP01 |
| T004 | WP01 |
| T005 | WP01 |
| T006 | WP01 |
| T007 | WP02 |
| T008 | WP02 |
| T009 | WP02 |
| T010 | WP02 |
| T011 | WP03 |
| T012 | WP03 |
| T013 | WP03 |
| T014 | WP03 |
| T015 | WP03 |
| T016 | WP03 |
| T017 | WP04 |
| T018 | WP04 |
| T019 | WP04 |

## Work Packages

### WP01 – Foundation: crate, ids, model, limits, backend trait, fake backend (priority P1)
- Included subtasks: T001 T002 T003 T004 T005 T006
- Prompt: `tasks/WP01-foundation-ids-model-fake.md`
- Dependencies: none

### WP02 – Selector parser and filter matching (priority P1)
- Included subtasks: T007 T008 T009 T010
- Prompt: `tasks/WP02-selector-and-filter.md`
- Dependencies: WP01

### WP03 – Driver reads: window info, node info, listing, redaction, truncation (priority P1)
- Included subtasks: T011 T012 T013 T014 T015 T016
- Prompt: `tasks/WP03-driver-reads.md`
- Dependencies: WP02

### WP04 – xa11y backend (feature) and docs (priority P1)
- Included subtasks: T017 T018 T019
- Prompt: `tasks/WP04-xa11y-backend-and-docs.md`
- Dependencies: WP03
