---
work_package_id: WP02
title: Menu model, egui app and launcher, wiring, docs
dependencies:
- WP01
requirement_refs:
- FR-002
- FR-003
- FR-006
- NFR-001
- NFR-002
planning_base_branch: feat/gui-shell
merge_target_branch: feat/gui-shell
branch_strategy: Planning artifacts for this mission were generated on feat/gui-shell. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-shell unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-shell-01M7XZBN
base_commit: ff89f3a08a5ba97e2522f1d23beebe8097b8eab6
created_at: '2026-11-21T02:40:38.502923+00:00'
subtasks:
- T006
- T007
- T008
- T009
- T010
- T011
- T012
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/egui_gui.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/menu.rs
- crates/handsfree/src/app.rs
- crates/handsfree/src/egui_gui.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/src/main.rs
- crates/handsfree/Cargo.toml
- Cargo.toml
- crates/handsfree/tests/process.rs
- docs/help/README.md
- README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Menu model, egui app and launcher, wiring, docs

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
- **Planning base branch**: `feat/gui-shell`
- **Merge target branch**: `feat/gui-shell`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-shell-01M7XZBN/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

An egui window with a Quit menu, started by the GUI hook on the main thread; docs and process tests updated (FR-002, FR-003, FR-006, NFR-001, NFR-002).

## Subtasks

### T006 – Dependencies
Add `eframe` and (dev) `egui_kittest` to the root `[workspace.dependencies]` and the crate (current versions from the registry; eframe 0.37 and egui_kittest 0.37 were verified to build here). Do NOT add tray-icon.

### T007 – Menu model (test first)
`menu.rs`: `#[non_exhaustive] pub enum MenuAction { Quit }`, `pub struct MenuItem { pub label: &'static str, pub action: MenuAction }`, `pub fn menu_items() -> Vec<MenuItem>` (Quit). Tests: Quit present exactly once.

### T008 – App (test first)
`app.rs`: `HandsfreeApp` implementing `eframe::App` (read the pinned eframe source for the trait signature). A menu bar built from `menu_items()`; clicking calls `apply(action) -> Effect` where `Effect::Quit` sends a viewport Close command. Headless egui_kittest test: render, find the Quit menu entry; unit test `apply(Quit) == Effect::Quit`.

### T009 – EguiGui launcher
`egui_gui.rs`: `EguiGui` implements `GuiLauncher`: `eframe::run_native("handsfree", NativeOptions::default(), ...)` on the calling (main) thread; `Err` becomes `GuiError` (warning upstream, MCP keeps running); `Ok` returns `GuiOutcome::Closed`. A real-window test is `#[ignore]` (remote test machine).

### T010 – Wire main and process tests
`main` uses `EguiGui` when the setting is enabled (RunConfig.start_gui), else skips the hook; `PlaceholderGui` remains for tests. In `tests/process.rs` every temp settings file starts with `[gui]\nenabled = false` so no window opens on a developer machine (adjust the first-run assertion: the file is created by the unit tests in tests/settings.rs).

### T011 – Docs and blocker
`docs/help/README.md` Settings table: add the `gui` group; describe the window and Quit. `README.md` quick start: one line on the window. `docs/architecture.md` or the help page: a short note that the tray icon (tray-icon) needs GTK/appindicator development libraries, is not built yet, and stays on ticket hf-kkz.1.

### T012 – Final gate
`make quality-gate`; dependency diff shows only eframe and egui_kittest.

## Definition of Done

- The window opens on the main thread with a Quit menu; closing or Quit stops handsfree with 0.
- No display or `gui.enabled = false` runs as before.
- Docs record the tray blocker; only eframe and egui_kittest added; `make quality-gate` passes headless.

## Risks and reviewer guidance

- eframe trait signature; read the source.
- Reviewer: no test opens a real window in the gate.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
