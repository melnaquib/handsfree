# Tasks: GNOME highlight overlay

Mission `gnome-highlight-overlay-01M96A8K`. Branch `feat/gnome-highlight-overlay` (planning base and merge target). Single work package.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests: `Rect` validation, gdbus argument building, once-per-episode log, extension text checks | WP01 | |
| T002 | Extension files `metadata.json` and `extension.js` (GNOME 45 module style) | WP01 | [P] |
| T003 | `highlight.rs`: `Rect`, constants, `Highlighter`, `GdbusHighlighter`, `NoHighlight`, `Overlay` | WP01 | |
| T004 | `doctor.rs`: embedded files, install, enable, report, with fake runner tests | WP01 | |
| T005 | `handsfree doctor` argument and main wiring | WP01 | |
| T006 | Docs: help, tech-stack gui, untested notes | WP01 | [P] |
| T007 | Gate: cargo fmt, clippy, tests for handsfree | WP01 | |

## Work Packages

### WP01 - extension, client and doctor (priority P1)
- Goal: FR-001 to FR-008, NFR-001 to NFR-003.
- Included subtasks: T001 T002 T003 T004 T005 T006 T007
- Dependencies: none. Risks: the GJS code cannot be run here; keep it small and check it by text tests.

## Dependencies and parallelism

Single package.

## MVP scope

WP01 is the whole mission.
