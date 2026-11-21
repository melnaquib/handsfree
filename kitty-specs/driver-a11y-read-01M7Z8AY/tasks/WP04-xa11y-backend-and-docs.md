---
work_package_id: WP04
title: xa11y backend (feature) and docs
dependencies:
- WP03
requirement_refs:
- FR-012
- C-004
planning_base_branch: feat/driver-a11y-read
merge_target_branch: feat/driver-a11y-read
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-read. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-read unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-read-01M7Z8AY
base_commit: c1b854e730eec7ed92117d3be39da0d602b8a726
created_at: '2026-11-21T14:43:15.838049+00:00'
subtasks:
- T017
- T018
- T019
phase: Phase 04
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/
create_intent:
- crates/hf-driver-a11y/src/xa11y_backend.rs
- crates/hf-driver-a11y/tests/xa11y_real.rs
- docs/drivers/a11y/README.md
- docs/help/README.md
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/xa11y_backend.rs
- crates/hf-driver-a11y/tests/xa11y_real.rs
- docs/drivers/a11y/README.md
- docs/help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP04 – xa11y backend (feature) and docs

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

xa11y backend (feature) and docs (FR-012, C-004). Feature build and clippy pass; docs describe the implemented behaviour; gate passes.

## Subtasks

### T017 – xa11y backend under feature `xa11y`
`Xa11yBackend` implements `A11yBackend` using xa11y 0.16.1 (`App`/`Element`: list apps and windows, children, role, name, value, states, bounds, actions). Handles are backend-assigned ids kept in a cache owned by the backend (opaque `String`). Map xa11y errors to `A11yError` (permission/unavailable to `Unavailable`). Must compile with `cargo build -p hf-driver-a11y --features xa11y` and pass clippy `-D warnings`. If an xa11y call cannot supply a field, leave it empty and note it in the docs.

### T018 – Real-desktop tests (ignored)
`tests/xa11y_real.rs`: `#[ignore]` tests (list windows is non-empty; a window's tree reads) behind the feature. They run only on the remote test machine (`make test-ui`).

### T019 – Docs
Update `docs/drivers/a11y/README.md` (what is implemented: crate, trait, ids, limits, selector forms, `~=` deferred, states as attributes (no `:state(x)`), redaction, stale rule) and `docs/help/README.md` (short note that read tools arrive with the MCP epic). Run `make quality-gate`.

## Definition of Done

Feature build and clippy pass; docs describe the implemented behaviour; gate passes. `make quality-gate` passes; no unrequested dependency.
