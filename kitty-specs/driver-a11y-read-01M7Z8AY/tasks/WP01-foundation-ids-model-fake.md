---
work_package_id: WP01
title: 'Foundation: crate, ids, model, limits, backend trait, fake backend'
dependencies: []
requirement_refs:
- FR-001
- FR-008
- FR-009
- FR-011
planning_base_branch: feat/driver-a11y-read
merge_target_branch: feat/driver-a11y-read
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-read. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-read unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-read-01M7Z8AY
base_commit: c1b854e730eec7ed92117d3be39da0d602b8a726
created_at: '2026-11-21T14:34:44.840485+00:00'
subtasks:
- T001
- T002
- T003
- T004
- T005
- T006
phase: Phase 01
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/Cargo.toml
- crates/hf-driver-a11y/src/lib.rs
- crates/hf-driver-a11y/src/error.rs
- crates/hf-driver-a11y/src/id.rs
- crates/hf-driver-a11y/src/model.rs
- crates/hf-driver-a11y/src/limits.rs
- crates/hf-driver-a11y/src/backend.rs
- crates/hf-driver-a11y/src/fake.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/Cargo.toml
- crates/hf-driver-a11y/src/lib.rs
- crates/hf-driver-a11y/src/error.rs
- crates/hf-driver-a11y/src/id.rs
- crates/hf-driver-a11y/src/model.rs
- crates/hf-driver-a11y/src/limits.rs
- crates/hf-driver-a11y/src/backend.rs
- crates/hf-driver-a11y/src/fake.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP01 – Foundation: crate, ids, model, limits, backend trait, fake backend

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/driver-a11y-read`
- **Merge target branch**: `feat/driver-a11y-read`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap`/`expect` outside test code. Library errors use `thiserror`.
- Only `serde`, `serde_json`, `thiserror` (workspace) and optional `xa11y =0.16.1`. No regex or other crate.
- `make quality-gate` must pass. Real-desktop tests are `#[ignore]`d.
- Do not edit other crates. A one-line edit outside `owned_files` (workspace `Cargo.toml`, `lib.rs` `pub mod`) is allowed with a note in the Activity Log.
- Read first: `kitty-specs/driver-a11y-read-01M7Z8AY/spec.md`, `plan.md`, `research.md`, `data-model.md`, `docs/drivers/a11y/README.md`.

## Objectives & Success Criteria

Foundation: crate, ids, model, limits, backend trait, fake backend (FR-001, FR-008, FR-009, FR-011). `cargo test -p hf-driver-a11y` passes; ids, limits and fake behave as listed.

## Subtasks

### T001 – Crate skeleton
Add `crates/hf-driver-a11y` to the workspace `members` in `Cargo.toml` (one-line edit outside `owned_files`; note it). Crate deps: `serde` (derive), `serde_json`, `thiserror` from the workspace. Feature `xa11y` (off by default) declared now with optional dependency `xa11y = "=0.16.1"` (exact pin). `lib.rs` declares ALL modules now: `error id model limits backend fake selector filter driver` and `#[cfg(feature = "xa11y")] xa11y_backend`, plus re-exports; create empty placeholder files for `selector.rs filter.rs driver.rs xa11y_backend.rs` only if later packages would otherwise fail to compile — instead, later packages add their own `pub mod` line (one-line edits to `lib.rs`, allowed with a note). Workspace lints: `[lints] workspace = true`.

### T002 – `A11yError` (test first)
`thiserror` enum: `Unavailable(String)`, `Unsupported(&'static str)`, `UnknownId(String)`, `StaleId{id,generation,current}`, `BadSelector(SelectorError)` (the `SelectorError{pos:usize,message:String}` type lives here too), `Backend(String)`.

### T003 – Typed ids (test first)
`WindowId{generation:u64,handle:String}`, `NodeId{...}`; `Display` `g<gen>:<handle>` and `FromStr` (reject malformed), serde as the string form. Test round trip and rejection of `x`, `g:`, `gx:h`.

### T004 – Model records
`Bounds{x,y,w,h:i32}`, `WindowInfo{id,title,app,pid,bounds,focused,state}`, `NodeInfo{id,role,name,value,states,actions,bounds,text,children}`; serde with `skip_serializing_if` for empty/None (compact). `Field` enum (`Id Role Name Value States Actions Bounds Text Children`) with `FromStr` snake_case and `Fields` helper (`all()`, `from_list`). Test compact serialization omits empties.

### T005 – Limits (test first)
`Caps{default_depth:8,default_nodes:500,max_depth:32,max_nodes:5000,max_bytes:262144}` constants. `Limits{depth:Option<usize>,nodes:Option<usize>}` and `Limits::resolve()` returning `(depth,nodes,clamped:bool)`. Tests: default, below cap, above cap clamped and flagged, zero treated as one.

### T006 – Backend trait and fake
`trait A11yBackend: Send+Sync { fn windows(&self)->Result<Vec<RawWindow>,A11yError>; fn window_roots(&self,window:&str)->Result<Vec<String>,A11yError>; fn node(&self,handle:&str)->Result<RawNode,A11yError>; }` where `RawWindow{handle,title,app,pid,bounds,focused,state}` and `RawNode{role,name,value,states,actions,bounds,text,children:Vec<String>,password:bool}` (all `Clone`). Missing handle returns `A11yError::UnknownId`. `FakeBackend` builder: `FakeBackend::new()`, `.window(...)`, `.node(...)` building an in-memory tree with handles `w1`, `n1`...; plus `remove(handle)` to simulate closing; plus an `unavailable()` mode returning `Unavailable`. Tests for it.

## Definition of Done

`cargo test -p hf-driver-a11y` passes; ids, limits and fake behave as listed. `make quality-gate` passes; no unrequested dependency.
