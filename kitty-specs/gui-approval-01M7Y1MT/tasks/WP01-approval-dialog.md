---
work_package_id: WP01
title: Approval channel, dialog and default deny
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
planning_base_branch: feat/gui-approval
merge_target_branch: feat/gui-approval
branch_strategy: Planning artifacts for this mission were generated on feat/gui-approval. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-approval unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-approval-01M7Y1MT
base_commit: 5c30225e837ad9521f48dab71da6d8e8456a6ecc
created_at: '2026-11-21T03:16:26.481372+00:00'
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
- crates/handsfree/src/approval.rs
execution_mode: code_change
model: ''
owned_files:
- crates/handsfree/src/approval.rs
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

# Work Package Prompt: WP01 – Approval channel, dialog and default deny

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
- **Planning base branch**: `feat/gui-approval`
- **Merge target branch**: `feat/gui-approval`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap` or `expect` outside test code (clippy denies them). Library errors use `thiserror`.
- No new crate or dependency beyond what the plan lists. Anything else: stop and record it in the Activity Log.
- `make quality-gate` (fmt check, clippy `-D warnings`, `cargo test --all-features`) must pass before review. Tests that need a display or drive the real desktop are `#[ignore]` and run only on the remote test machine.
- Do not edit the template crates `crates/hf-handeye-server`, `crates/hf-server-common`, `crates/hf-handeye-core`.
- Stay inside `owned_files`; a small justified edit outside them (for example one `pub mod` line) is allowed with a one-line note in the Activity Log.
- Read first: `kitty-specs/gui-approval-01M7Y1MT/spec.md`, `plan.md`, `research.md`, `data-model.md`, `.kittify/charter/charter.md`.

## Objectives & Success Criteria

An approval dialog and request channel where only the GUI can decide and everything defaults to deny (FR-001..FR-006).

## Subtasks

### T001 – Channel and default deny (test first)
`approval.rs`: types per `data-model.md`; `channel()` using `std::sync::mpsc`; unique ids from an atomic counter. Tests: Approved/Denied delivered; dropping the inbox gives Denied to waiting and later tickets; `wait_timeout` expiry gives Denied; FIFO order; ids unique.

### T002 – Only the GUI can answer (test)
`ApprovalRequester` has no method that returns or sets a decision; `ApprovalInbox` is not `Clone`. Add a compile-time check (a `static_assertions`-free trick: a test fn asserting `Requester: Clone + Send` and a doc comment) and a test that the only path from request to decision is `inbox.decide`.

### T003 – Dialog UI (test first)
`approval::show(ui, &ApprovalRequest) -> Option<Decision>`: heading by kind (`Approve`, `Handoff`, `Checkpoint` requested), the message, buttons `Approve` and `Deny`. Headless kittest: labels present for each kind; clicking Deny returns `Denied`.

### T004 – App, launcher and main wiring
`HandsfreeApp::with_inbox(ApprovalInbox)`; `windows` polls the inbox, shows `egui::Window` `Approval needed` for `current()`, applies `decide`, and requests a repaint every 100 ms. `EguiGui::with_approvals(inbox)` (inbox in a `Mutex<Option<..>>`, taken in `start`); `main` creates `channel()` and keeps the requester for the Run engine. Test: request then headless frame shows the dialog; clicking Approve gives the ticket `Approved`.

### T005 – Docs and gate
`docs/help/README.md`: approval dialog behaviour (only you can approve; closing handsfree denies). `make quality-gate`.

## Definition of Done

- A request shows the dialog; Approve/Deny reach the asker; closed GUI, drop and timeout mean Denied; requester cannot answer.
- Tests headless; no new dependency; `make quality-gate` passes.

## Risks and reviewer guidance

- Reviewer: confirm no code path lets the requester side or an MCP tool produce an Approved decision.

## Activity Log

- 2026-11-21T02:30:00Z – system – Prompt generated via /spec-kitty.tasks
