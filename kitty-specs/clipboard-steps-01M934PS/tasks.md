# Tasks: Clipboard steps, copy and paste

Mission `clipboard-steps-01M934PS`. Branch `feat/clipboard-steps` (planning base and merge target). Single work package, implemented in the mission branch worktree.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests: chord parser, delay, size limit, fake clipboard paste/restore cases | WP01 | |
| T002 | `clipboard.rs`: traits, chord parser, delay, arboard impl, `NoKeys` | WP01 | |
| T003 | Paste and copy algorithms with restore on failure | WP01 | |
| T004 | Step structs, steps, driver port, tool list test | WP01 | |
| T005 | Docs: drivers README, a11y README, permissions, tech-stack | WP01 | |
| T006 | Gate: cargo fmt, clippy, tests for hf-driver-a11y | WP01 | |

## Work Packages

### WP01 - clipboard steps (priority P1)
- Goal: both steps with the traits and fakes (FR-001 to FR-015, NFR-001 to NFR-007).
- Included subtasks: T001 T002 T003 T004 T005 T006
- Dependencies: none. Risks: no real key sender until hf-vfj.4.

## Dependencies and parallelism

Single package.

## MVP scope

WP01 is the whole mission.
