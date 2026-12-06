---
work_package_id: WP02
title: CLI entry and docs
dependencies:
- WP01
requirement_refs:
- FR-006
- FR-008
planning_base_branch: feat/highlight-overlay
merge_target_branch: feat/highlight-overlay
branch_strategy: Planning artifacts for this mission were generated on feat/highlight-overlay. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/highlight-overlay unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-highlight-overlay-01M96A92
base_commit: f3d032ea3f2139584e4eb3720c619fdcccb07d67
created_at: '2026-12-06T18:46:22.103008+00:00'
subtasks:
- T004
- T005
phase: Implementation
history:
- at: '2026-12-06T18:50:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/config.rs
- crates/handsfree/src/main.rs
- docs/tech-stack/gui.md
- help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 - CLI entry and docs

## Do This First: Load Agent Profile

Load the agent profile `implementer-ivan` (role `implementer`) and follow its guidance.

## Review Feedback

Check `review_ref` in the Activity Log or `spec-kitty agent tasks status`. Address every item first.

## Project rules

- Tests first. No `unwrap`/`expect` outside tests. No new dependency. Keep edits to shared files minimal.
- Gate: `cargo fmt`, `cargo clippy -p handsfree -p hf-gui --all-targets -- -D warnings`, `cargo test -p handsfree -p hf-gui`.
- Read first: `spec.md`, `plan.md`.

## Subtasks

### T004 - Command::Highlight (tests first)
In `config.rs` add `Command::Highlight { x, y, width, height, seconds }` (f32; drop `Eq` from the derive), parse `highlight X Y W H [SECONDS]` (default 3), error `StartError` (reuse an existing variant or add one small variant) for a missing or non-numeric argument. In `main.rs` `show_window`, call `hf_gui::highlight_window(x, y, width, height, Duration::from_secs_f32(seconds))`; the no-GUI build reports "no GUI" as now. Tests: parse with and without seconds; missing and non-numeric arguments are errors; existing tests still pass.

### T005 - Docs
`docs/tech-stack/gui.md` platform notes: overlay works on X11, Windows, macOS, Wayland unsupported, why, what is untested, `handsfree highlight` to try it. `help/README.md`: one short section on the command. Docs index row only if a file is added (none expected).

## Definition of Done

- Parsing tests pass, the command is wired, docs updated, gate commands pass.

## Reviewer guidance

- Docs must state plainly that the overlay was not run on a real display in this mission.

## Activity Log

- 2026-12-06T18:50:00Z - system - Prompt generated via /spec-kitty.tasks
