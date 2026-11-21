---
work_package_id: WP03
title: 'Driver reads: window info, node info, listing, redaction, truncation'
dependencies:
- WP02
requirement_refs:
- FR-002
- FR-003
- FR-004
- FR-005
- FR-007
- FR-008
- FR-010
- NFR-001
- NFR-002
planning_base_branch: feat/driver-a11y-read
merge_target_branch: feat/driver-a11y-read
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-read. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-read unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-read-01M7Z8AY
base_commit: c1b854e730eec7ed92117d3be39da0d602b8a726
created_at: '2026-11-21T14:41:15.011001+00:00'
subtasks:
- T011
- T012
- T013
- T014
- T015
- T016
phase: Phase 03
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/read.rs
- crates/hf-driver-a11y/tests/limits.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/tests/read.rs
- crates/hf-driver-a11y/tests/limits.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP03 – Driver reads: window info, node info, listing, redaction, truncation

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

Driver reads: window info, node info, listing, redaction, truncation (FR-002, FR-003, FR-004, FR-005, FR-007, FR-008, FR-010, NFR-001, NFR-002). `cargo test -p hf-driver-a11y` passes; every acceptance scenario of the spec has a test.

## Subtasks

### T011 – `A11yDriver` and generation (test first)
`A11yDriver<B: A11yBackend>{backend,generation:AtomicU64}`. `list_windows()->Result<Vec<WindowInfo>>` bumps the generation (a new desktop snapshot) and returns ids of the new generation. A helper `check(id_generation)` rejects older generations with `StaleId`.

### T012 – Window info by id
`window_infos(&[WindowId])->Vec<Result<WindowInfo>>` (one result per id so one bad id does not hide the others): stale, unknown (backend `UnknownId`) and ok cases.

### T013 – Node info by id and redaction
`node_infos(&[NodeId], &Fields, verbose)->Vec<Result<NodeInfo>>`; password nodes get `value` replaced by `"[redacted]"` and text dropped; compact unless `verbose`. Tests include the password case and a removed node mapped to a stale/unknown error.

### T014 – List window nodes with limits
`list_window_nodes(&[WindowId], &Limits, &Fields, filter:Option<&Selector>)->Result<ListResult>`; DFS preorder via `window_roots` and `node`; depth and node caps from `Limits::resolve`, byte cap `Caps::max_bytes` measured on serialized nodes; `ListResult{nodes:Vec<NodeInfo>,truncated:bool,clamped:bool,total_seen:usize}`; with no filter the result is a tree (children nested), with a filter a flat list of matches in document order (`:nth` applied). Truncated true whenever any cap cut the walk.

### T015 – List desktop nodes by filter
`list_nodes(&Selector,&Limits,&Fields)->Result<ListResult>`: bumps the generation, walks all windows, flat matches. `list_nodes_str(&str,..)` parses then calls it (selector error becomes `BadSelector`). Test: selector string and typed filter give equal results.

### T016 – Safety tests
No-acting test: the trait has no mutating method (assert by the `FakeBackend` recording only read calls). Backend unavailable returns `Unavailable` from every call, no hang. Empty desktop returns an empty list.

## Definition of Done

`cargo test -p hf-driver-a11y` passes; every acceptance scenario of the spec has a test. `make quality-gate` passes; no unrequested dependency.
