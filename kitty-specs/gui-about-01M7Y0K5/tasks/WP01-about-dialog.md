---
work_package_id: WP01
title: About window and menu entry
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- NFR-001
- NFR-002
planning_base_branch: feat/gui-about
merge_target_branch: feat/gui-about
branch_strategy: Planning artifacts for this mission were generated on feat/gui-about. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-about unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-about-01M7Y0K5
base_commit: 8166bf79382310f78bfce5f52030d7f1c610f0ac
created_at: '2026-11-21T02:58:11.408771+00:00'
subtasks:
- T001
- T002
- T003
- T004
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/about.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/about.rs
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/Cargo.toml
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – About window and menu entry

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Review Feedback

Check the `review_ref` in the Activity Log below or `spec-kitty agent tasks status`. Address every feedback item before declaring this work package done.

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/gui-about`
- **Merge target branch**: `feat/gui-about`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-about-01M7Y0K5/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

An About window with name, version, licence and link, opened from the menu (FR-001..FR-004).

## Subtasks

### T001 – AboutInfo (test first)
`about.rs`: `AboutInfo { name, version, license, repository }` and `AboutInfo::current()` from `env!("CARGO_PKG_NAME")`, `CARGO_PKG_VERSION`, `CARGO_PKG_LICENSE`, `CARGO_PKG_REPOSITORY`; add `repository.workspace = true` to `crates/handsfree/Cargo.toml`. Tests: name is `handsfree`, version non-empty, licence `Apache-2.0`, link starts with `https://`.

### T002 – About window UI
`about::show(ui, &AboutInfo)` draws labels (name as heading, `Version x`, `License x`, the link as text) and a Close button returning whether to close. Headless kittest test finds the heading and version text.

### T003 – Menu item and app wiring
`MenuAction::About` (label `About handsfree`) in `menu_items()`; `HandsfreeApp` gets `about_open`; `apply(About)` sets it; `windows` shows an `egui::Window` titled `About`; choosing About twice shows one window. Tests: apply opens it; kittest finds the menu entry and, after apply, the version text.

### T004 – Docs and gate
`docs/help/README.md`: one line on About. `make quality-gate` (headless).

## Definition of Done

- About item opens a window with name, version, licence and link from build data; closes cleanly.
- Tests headless; no new dependency; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: no hard-coded version text; the window does nothing but display.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
