# Tasks: Async steps and dialogs

Mission `async-steps-dialogs-01M96DJB`. Branch `feat/async-steps-dialogs` (planning base and merge target). Three work packages.

## Subtask Index

| ID | Description | WP | Parallel |
|----|-------------|----|----------|
| T001 | Failing tests for `wait_async`, `ask_async`/`confirm_async` shape and timeout (no real box) | WP01 | [P] |
| T002 | `hf-gui`: tokio edge in Cargo.toml, `wait_async`, `ask_async`, `confirm_async`, re-export | WP01 | [P] |
| T003 | Gate for hf-gui | WP01 | |
| T004 | Failing tests: async `human` hooks, `approve_plan` timeout, async `run_sequence`/`begin_plan` | WP02 | |
| T005 | `hf-driver`: `DialogFuture`/`DialogFn`, async `confirm`/`notify`/`approve_plan`, async `begin_plan` and `run_sequence`, remove `sync_block_on` | WP02 | |
| T006 | `hf-driver-a11y`: `blocking` helper, all 18 steps `async fn`, `begin_plan` with the approval timeout | WP02 | |
| T007 | Await in every caller and test; tests for no-stall, panic to error, pmcp call of an async step, plan timeout | WP02 | |
| T008 | `handsfree`: hooks over `confirm_async` / `ask_async` | WP02 | |
| T009 | Gate for hf-driver, hf-driver-a11y, hf-driver-macros, handsfree, hf-handeye-core | WP02 | |
| T010 | Docs: step-macros.md, architecture.md, README.md, a11y/README.md, gui.md | WP03 | |
| T011 | Final gate over all crates | WP03 | |

## Work Packages

### WP01 - async dialogs in hf-gui (priority P1)
- Goal: `ask_async` and `confirm_async` (FR-004, FR-012 for hf-gui).
- Included subtasks: T001 T002 T003
- Dependencies: none. Risks: a real box cannot be shown; the thread/oneshot helper is generic so tests use a fake closure.

### WP02 - async steps, hooks and plan timeout (priority P1)
- Goal: FR-001 to FR-003, FR-005 to FR-011, FR-012 for a11y, NFR-001, NFR-002.
- Included subtasks: T004 T005 T006 T007 T008 T009
- Dependencies: WP01 (handsfree hooks call the async dialogs). Risks: step futures must be `Send`; a build break across crates until all of it is in.

### WP03 - documentation (priority P2)
- Goal: FR-013.
- Included subtasks: T010 T011
- Dependencies: WP01, WP02.

## Dependencies and parallelism

WP01 first; WP02 after it (the `handsfree` hook needs `confirm_async`); WP03 last.

## MVP scope

WP01 and WP02.
