# Tasks: Settings with confy

Mission `settings-confy-01M7XYM6`. Branch `feat/settings-confy` (planning base and merge target). Subtask rows are reference rows; completion is recorded with `spec-kitty agent tasks mark-status`.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Dependencies | WP01 | |
| T002 | Types and defaults | WP01 | |
| T003 | Validation | WP01 | |
| T004 | Load and save | WP01 | |
| T005 | Tests in tests/settings.rs | WP01 | |
| T006 | Gate | WP01 | |
| T007 | RunConfig from Settings | WP02 | |
| T008 | Errors and main | WP02 | |
| T009 | Process tests | WP02 | |
| T010 | Docs | WP02 | |
| T011 | Final gate | WP02 | |

## Work Packages

### WP01 – Settings types, validation, load and save (priority P1)
- Goal: A typed `Settings` with defaults, validation, and confy load/save, in `crates/handsfree/src/settings.rs` (FR-001..FR-005, FR-008).
- Included subtasks: T001 T002 T003 T004 T005 T006
- Prompt: `tasks/WP01-settings-types-load-save.md`
- Dependencies: none. Risks: - The confy error text for unknown fields: the test asserts the key name appears; if confy hides it, validate with a second deserialize step and keep the message naming the key.
- Reviewer: confirm no test touches the real config file and no secret appears in messages.

### WP02 – Run follows settings, process tests and docs (priority P1)
- Goal: `RunConfig` is built from `Settings`; `defaults.rs` is gone; `main` loads settings and exits 1 on a bad file; docs updated (FR-006, FR-007, NFR-001).
- Included subtasks: T007 T008 T009 T010 T011
- Prompt: `tasks/WP02-run-from-settings-docs.md`
- Dependencies: WP01. Risks: - Process tests must never use the real settings file.
- Reviewer: loopback is still enforced in `start_mcp_http`; no bind setting exists.

## Dependencies and parallelism

WP01 -> WP02. Sequential on purpose: the packages share files in the crate.

## MVP scope

All packages are required for the ticket's acceptance criteria.
