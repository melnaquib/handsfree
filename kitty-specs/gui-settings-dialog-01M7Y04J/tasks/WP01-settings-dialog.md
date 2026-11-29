---
work_package_id: WP01
title: Settings dialog and menu entry
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- NFR-001
- NFR-002
planning_base_branch: feat/gui-settings-dialog
merge_target_branch: feat/gui-settings-dialog
branch_strategy: Planning artifacts for this mission were generated on feat/gui-settings-dialog. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-settings-dialog unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-settings-dialog-01M7Y04J
base_commit: 3efd4085a0d53e0645e076df657b769a2a8208b4
created_at: '2026-11-21T02:50:03.227308+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/settings_dialog.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/settings_dialog.rs
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/egui_gui.rs
- crates/handsfree/src/main.rs
- crates/handsfree/src/lib.rs
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Settings dialog and menu entry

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
- **Planning base branch**: `feat/gui-settings-dialog`
- **Merge target branch**: `feat/gui-settings-dialog`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-settings-dialog-01M7Y04J/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

A Settings dialog that shows and saves every setting, opened from the menu (FR-001..FR-006).

## Subtasks

### T001 – SettingsDialog state and try_save (test first)
`settings_dialog.rs`: `SettingsDialog::new(&Settings, PathBuf)`, `try_save(&mut self) -> Result<Settings, SettingsError>` (build from draft + folder buffers, `save_to(path)`, set `error` on failure). Tests with temp files: valid change saved and reloaded equal; port 0, `after_time` without duration, key pasted in `api_key_env` all fail, file byte-identical/not created, message names the setting and does not contain the pasted key.

### T002 – Dialog UI
`ui(&mut self, ui) -> DialogEvent`: headings MCP, Logs, Screenshots, Permissions, Run, LLM, jev, GUI; labelled widgets: `Serve MCP over stdio`, `Serve MCP over HTTP`, `HTTP port (loopback only)`, `Log folder`, `Screenshots enabled`, `Screenshot folder`, `Screenshot interval (s)`, `Permissions expire` (combo of the four values), `Expire after (s)`, `Remember permissions across sessions`, `Pause on user activity`, `Default step delay (ms)`, for llm and jev: `enabled`, `Endpoint`, `Model`, `API key variable name` (hint: the NAME of an environment variable, never the key), `Start the GUI`. Buttons Save and Cancel; the error text is shown in red; the note `Changes apply the next time handsfree starts.`

### T003 – Headless UI tests
egui_kittest: every heading and label from T002 is found; clicking Cancel returns `DialogEvent::Cancelled`; with invalid draft, clicking Save keeps `DialogEvent::None` and shows the setting name.

### T004 – Menu item and app window
`MenuAction::Settings` (label `Settings…`) in `menu.rs`; `HandsfreeApp::new(settings, path)` holds them; `apply(Settings)` opens a `SettingsDialog` shown in an `egui::Window`; Saved replaces the stored settings and closes it. Update `EguiGui::new(settings, path)` and `main` (`settings_path()`). Test: apply(Settings) opens the dialog; kittest finds the menu entry.

### T005 – Docs and gate
`docs/help/README.md`: Settings can also be edited from the menu (restart to apply). `make quality-gate` (headless).

## Definition of Done

- Settings menu item opens a dialog with every setting; Save validates and writes; invalid input refused, file untouched; Cancel discards.
- Tests headless; no new dependency; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: no test writes the real settings path; no pasted key is shown in any message.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
