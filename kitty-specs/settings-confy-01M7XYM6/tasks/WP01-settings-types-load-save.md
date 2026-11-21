---
work_package_id: WP01
title: Settings types, validation, load and save
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-008
- NFR-002
- NFR-003
planning_base_branch: feat/settings-confy
merge_target_branch: feat/settings-confy
branch_strategy: Planning artifacts for this mission were generated on feat/settings-confy. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/settings-confy unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-settings-confy-01M7XYM6
base_commit: 1b53427d5d2ab7068a84943c07f77fcaadac8be1
created_at: '2026-11-21T02:25:32.723590+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
- T006
phase: Implementation
history:
- at: '2026-11-21T02:30:00Z'
  actor: system
  action: Prompt generated via /spec-kitty.tasks
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/src/settings.rs
- crates/handsfree/tests/settings.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/settings.rs
- crates/handsfree/tests/settings.rs
- crates/handsfree/Cargo.toml
- Cargo.toml
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Settings types, validation, load and save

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

A typed `Settings` with defaults, validation, and confy load/save, in `crates/handsfree/src/settings.rs` (FR-001..FR-005, FR-008).

## Subtasks

### T001 – Dependencies
Add `confy` and `directories` (both in docs/tech-stack/README.md) to the root `[workspace.dependencies]` (latest compatible versions; confy with its default TOML feature) and to `crates/handsfree/Cargo.toml`; add `serde` with `derive` (workspace). Add `pub mod settings;` to `lib.rs` (out-of-map line). Run `cargo check -p handsfree`.

### T002 – Types and defaults (test first)
Structs `Settings{mcp,logs,screenshots,permissions,run,llm,jev}` per `data-model.md`, each `Serialize, Deserialize, Debug, Clone, PartialEq`, `#[serde(default, deny_unknown_fields)]`. `PermissionExpiry` enum (`never`, `each_session`, `instantly`, `after_time`, serde snake_case). Folder defaults from `directories::ProjectDirs::from("","","handsfree")` config dir + `logs` / `recordings`, fallback to relative names. Tests: defaults equal the data-model table; port default is 54321 and appears once in the crate (the old `defaults.rs` stays until WP02).

### T003 – Validation (test first)
`Settings::validate(&self) -> Result<(), SettingsError>` with `SettingsError::{Load{path,message}, Save{path,message}, Invalid{setting,reason}}` (thiserror, one-line messages). Rules: port 1..=65535, `after_time` needs `expire_after > 0`, `api_key_env` empty or `[A-Za-z_][A-Za-z0-9_]*` (a value that looks like a key is rejected without echoing it), `interval_secs > 0`. Tests per rule; the message must not contain the rejected `api_key_env` value.

### T004 – Load and save (test first)
`settings_path() -> PathBuf` (`HANDSFREE_CONFIG` env override, else `confy::get_configuration_file_path("handsfree","settings")`), `Settings::load_from(&Path)` (confy `load_path`, then validate), `Settings::save_to(&Path)`, plus `load()`/`save()` using `settings_path()`. Map confy errors into `SettingsError` naming the path.

### T005 – Tests in tests/settings.rs
Using temp files under `std::env::temp_dir()` with unique names: missing file gives defaults and creates the file; empty file gives defaults; partial file keeps other defaults; round trip save/load equal; unknown key (`[mcp]\nbogus = 1`) fails and the message names `bogus` and the path; invalid values fail naming the setting. Never use the real config path.

### T006 – Gate
Run `make quality-gate`; confirm only `confy`, `directories` were added.

## Definition of Done

- `Settings` loads and saves with confy; defaults, validation and unknown-key reporting are tested.
- Only confy and directories added.
- `make quality-gate` passes.

## Risks and reviewer guidance

- The confy error text for unknown fields: the test asserts the key name appears; if confy hides it, validate with a second deserialize step and keep the message naming the key.
- Reviewer: confirm no test touches the real config file and no secret appears in messages.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
