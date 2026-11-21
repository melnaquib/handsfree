---
work_package_id: WP02
title: Run follows settings, process tests and docs
dependencies:
- WP01
requirement_refs:
- FR-006
- FR-007
- NFR-001
planning_base_branch: feat/settings-confy
merge_target_branch: feat/settings-confy
branch_strategy: Planning artifacts for this mission were generated on feat/settings-confy. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/settings-confy unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-settings-confy-01M7XYM6
base_commit: 1b53427d5d2ab7068a84943c07f77fcaadac8be1
created_at: '2026-11-21T02:29:07.969121+00:00'
subtasks:
- T007
- T008
- T009
- T010
- T011
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent: []
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/config.rs
- crates/handsfree/src/defaults.rs
- crates/handsfree/src/error.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/src/main.rs
- crates/handsfree/src/run.rs
- crates/handsfree/tests/process.rs
- crates/handsfree/tests/http_serve.rs
- docs/help/README.md
- README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Run follows settings, process tests and docs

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
- **Planning base branch**: `feat/settings-confy`
- **Merge target branch**: `feat/settings-confy`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/settings-confy-01M7XYM6/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

`RunConfig` is built from `Settings`; `defaults.rs` is gone; `main` loads settings and exits 1 on a bad file; docs updated (FR-006, FR-007, NFR-001).

## Subtasks

### T007 – RunConfig from Settings (test first)
`RunConfig::from_settings(&Settings)`: `serve_stdio = mcp.stdio`, `serve_http = mcp.http.enabled`, `http_addr = 127.0.0.1:<mcp.http.port>` (loopback fixed; no bind setting), `start_gui = true`. `RunConfig::default()` is `from_settings(&Settings::default())`. Delete `defaults.rs` and its `pub mod`; move any remaining constant use to `Settings::default()`. Tests: default config equals the old defaults; a custom port maps through; `serve_http=false` maps through.

### T008 – Errors and main
Add `StartError::Settings(#[from] SettingsError)` (message names path and cause). `main`: parse args, then `Settings::load()`; on error print `handsfree: <error>` to stderr and exit 1; build `RunConfig::from_settings`. `run_with` must tolerate `serve_http = false` (no HTTP handle, nothing else changes).

### T009 – Process tests
In `tests/process.rs` set `HANDSFREE_CONFIG` to a temp file for every launch (never the user's file) and keep the single test function. Add: no file gives exit-0 flow as before and the file is created; a file with another free port serves HTTP there; `[mcp]\nbogus = 1` exits 1 naming `bogus`; a file with `[mcp.http]\nport = 0` exits 1 naming the setting.

### T010 – Docs
`docs/help/README.md`: a Settings section (file location, `HANDSFREE_CONFIG`, the groups and defaults, loopback only, api_key_env holds a variable name). `README.md` Quick Start: mention the settings file and that the process creates it on first run.

### T011 – Final gate
`make quality-gate`; run the quickstart by hand; verify the dependency diff shows only confy and directories.

## Definition of Done

- handsfree behaves as before with no file, follows `mcp` settings, and refuses bad files with exit 1.
- `defaults.rs` removed; one source of defaults.
- Docs accurate; `make quality-gate` passes.

## Risks and reviewer guidance

- Process tests must never use the real settings file.
- Reviewer: loopback is still enforced in `start_mcp_http`; no bind setting exists.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
