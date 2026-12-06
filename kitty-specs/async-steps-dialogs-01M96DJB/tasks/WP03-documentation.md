---
work_package_id: WP03
title: Documentation
dependencies:
- WP01
- WP02
requirement_refs:
- FR-013
- NFR-001
planning_base_branch: feat/async-steps-dialogs
merge_target_branch: feat/async-steps-dialogs
branch_strategy: Planning artifacts for this mission were generated on feat/async-steps-dialogs. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/async-steps-dialogs unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-async-steps-dialogs-01M96DJB
base_commit: d99581532a685210ac918e48e1348c8fa5293e97
created_at: '2026-12-06T19:50:52.647850+00:00'
subtasks:
- T010
- T011
phase: Polish
history:
- at: '2026-12-06T19:50:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: docs/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- docs/drivers/step-macros.md
- docs/drivers/architecture.md
- docs/drivers/README.md
- docs/drivers/a11y/README.md
- docs/tech-stack/gui.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP03 – Documentation

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/async-steps-dialogs`
- **Merge target branch**: `feat/async-steps-dialogs`

## Project rules

- Docs state what is true now and what is untested. No mention of the reference project. No `OrExpr`.
- Read first: `spec.md`, `plan.md`, `research.md` of this mission.

## Subtasks

### T010 – Docs
- `docs/drivers/step-macros.md`: steps are `async fn`; blocking bodies in `spawn_blocking`; futures must be `Send`; spike result.
- `docs/drivers/architecture.md`: async steps, the `blocking` helper, async hooks, the plan question timeout, `begin_plan`/`run_sequence` async.
- `docs/drivers/README.md` and `docs/drivers/a11y/README.md`: the lines on `human::install` (async hooks), `approve_plan` (timeout), `begin_plan`.
- `docs/tech-stack/gui.md`: `ask_async` and `confirm_async`.

### T011 – Final gate
`cargo fmt --check`; clippy and tests for all six crates.

## Definition of Done

- Docs match the code; gate passes.

## Reviewer guidance

- Compare each doc claim with the code (names, signatures, defaults).

## Activity Log

- 2026-12-06T19:50:00Z – system – Prompt generated via /spec-kitty.tasks
