# Tasks: Highlight v2

Mission `highlight-v2-01M96DJ6`. Branch `feat/highlight-v2` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Tests: brand defaults, colour parsing, `[highlight]` settings, style resolution | WP01 | |
| T002 | `hf-brand` defaults, `hf-config::Highlight`, `HighlightStyle`, root Cargo lines | WP01 | |
| T003 | Settings dialog Highlight card with tests | WP01 | |
| T004 | Tests and pure functions of the egui overlay (validation, bounds, labels, viewport) | WP02 | |
| T005 | Overlay thread, global state, app, `highlight_show` / `highlight_hide` | WP02 | |
| T006 | Tray start and "Highlight test" entry | WP02 | |
| T007 | `Item`, `Highlighter`, `Overlay`, default duration, warnings (tests first) | WP03 | |
| T008 | `ZbusHighlighter` and real-daemon integration test | WP03 | |
| T009 | `EguiHighlighter`, backend choice, remove v1 window | WP03 | |
| T010 | Extension rewrite (Show, SetStyle, Hide, labels) | WP04 | |
| T011 | CLI with title and description | WP04 | |
| T012 | Docs, ADR 0008, help | WP04 | |

## Work Packages

### WP01 - Settings, brand defaults and dialog card (priority P1)
- Goal: FR-001, FR-002, FR-003, FR-012 (workspace lines).
- Included subtasks: T001 T002 T003
- Prompt: `tasks/WP01-settings-and-brand.md`
- Dependencies: none. Risks: struct literals of `Settings` elsewhere; shared dialog file.

### WP02 - egui overlay inside the tray app (priority P1)
- Goal: FR-007, FR-008, NFR-002.
- Included subtasks: T004 T005 T006
- Prompt: `tasks/WP02-egui-overlay-in-tray.md`
- Dependencies: WP01. Risks: live window unverifiable here.

### WP03 - handsfree entry point and zbus client (priority P1)
- Goal: FR-004, FR-005, FR-008, FR-009, FR-010, NFR-003, NFR-004.
- Included subtasks: T007 T008 T009
- Prompt: `tasks/WP03-handsfree-entry-point.md`
- Dependencies: WP01, WP02. Risks: dbus-daemon availability in the test.

### WP04 - Extension, CLI and docs (priority P2)
- Goal: FR-006, FR-011, FR-013, NFR-001.
- Included subtasks: T010 T011 T012
- Prompt: `tasks/WP04-extension-cli-docs.md`
- Dependencies: WP03. Risks: extension cannot be run here.

## Dependencies and parallelism

WP01, WP02, WP03, WP04 in a chain: WP03 removes code that WP02 leaves in place, so they are not parallel.

## MVP scope

All four packages; the GNOME path (WP01, WP03, WP04) is the first thing the owner can try.
