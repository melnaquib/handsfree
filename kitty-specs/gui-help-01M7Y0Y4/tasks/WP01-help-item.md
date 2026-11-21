---
work_package_id: WP01
title: Help item opening the user docs
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- NFR-001
- NFR-002
planning_base_branch: feat/gui-help
merge_target_branch: feat/gui-help
branch_strategy: Planning artifacts for this mission were generated on feat/gui-help. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-help unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-help-01M7Y0Y4
base_commit: a8a090da115257af6aeac1716c25a23d4e0c6cec
created_at: '2026-11-21T03:04:06.230210+00:00'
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
- crates/handsfree/src/help.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/help.rs
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/Cargo.toml
- Cargo.toml
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Help item opening the user docs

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
- **Planning base branch**: `feat/gui-help`
- **Merge target branch**: `feat/gui-help`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-help-01M7Y0Y4/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

A Help menu item that opens docs/help/README.md or the project help URL (FR-001..FR-004).

## Subtasks

### T001 – Dependency
Add `opener` (current version from the registry; it is in docs/tech-stack/README.md) to root `[workspace.dependencies]` and the crate.

### T002 – Resolve and open (test first)
`help.rs`: `trait Opener`, `SystemOpener` (calls `opener::open`), `resolve_help(search_dirs: &[PathBuf], repository: &str) -> String` returning the first existing `<dir>/docs/help/README.md` as a path string, else `<repository>/tree/main/docs/help`; `open_help(&dyn Opener, &[PathBuf], &str) -> Result<String, String>`. Tests with a fake opener and a temp dir: local file preferred, URL fallback, opener error returned.

### T003 – Menu item and app wiring
`MenuAction::Help` (label `Help`); `HandsfreeApp` gets `opener: Box<dyn Opener>` (default `SystemOpener`), `with_opener`, and `status: Option<String>`; `apply(Help)` computes search dirs (current dir, executable dir, two above it) and calls `open_help`; failure sets `status` shown as a label `Help could not be opened: ...`. Tests with a fake opener: apply(Help) records the target; failing opener sets the status; kittest finds the menu entry and the status text.

### T004 – Docs and gate
`docs/help/README.md`: Help item described. `make quality-gate`; dependency diff shows only opener.

## Definition of Done

- Help opens the local docs or the project URL; failures are shown, not crashes.
- Tests use a fake opener; only opener added; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: no test launches a real program; the opened target is only the docs file or the URL.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
