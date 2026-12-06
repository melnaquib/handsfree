---
work_package_id: WP02
title: Accessibility driver, the app and docs
dependencies:
- WP01
requirement_refs:
- FR-005
- FR-006
- FR-007
- FR-008
- FR-009
planning_base_branch: feat/gui-driver-approval
merge_target_branch: feat/gui-driver-approval
branch_strategy: Planning artifacts for this mission were generated on feat/gui-driver-approval. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gui-driver-approval unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-gui-driver-approval-01M96A9Z
base_commit: 4bc4616e9f04c807b82c798ecafb75e7b81be7c7
created_at: '2026-12-06T18:47:59.775136+00:00'
subtasks:
- T004
- T005
- T006
- T007
- T008
phase: Phase 2
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/tests/plan_approval.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/driver.rs
- crates/hf-driver-a11y/src/steps.rs
- crates/hf-driver-a11y/tests/common_steps.rs
- crates/hf-driver-a11y/tests/plan_approval.rs
- crates/handsfree/src/gui.rs
- crates/handsfree/Cargo.toml
- help/README.md
- docs/drivers/README.md
- docs/drivers/a11y/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP02 - Accessibility driver, the app and docs

## Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile in the frontmatter (`implementer-ivan`, role `implementer`, tool `claude`).

## Branch Strategy

- **Strategy**: single_branch. Planning base and merge target: `feat/gui-driver-approval`. Needs WP01.

## Project rules

- Test first. No `unwrap`/`expect` outside tests. No new third-party dependency; `handsfree/Cargo.toml` gets one path dependency `hf-driver = { path = "../hf-driver" }` and nothing else (shared file, keep the diff to that line). No `OrExpr`.
- Read first: spec.md, plan.md, `crates/hf-driver/src/human.rs` (WP01), `crates/hf-driver-a11y/src/{driver,steps,steps_act}.rs`, `crates/handsfree/src/gui.rs`, `crates/hf-gui/src/dialog.rs`.
- Gates: `cargo fmt`, `cargo clippy -p hf-driver-a11y -p handsfree --all-targets -- -D warnings`, `cargo test` of both. Never open a real box in a test.
- Commit with targeted staging and the repo attribution lines.

## Subtasks

### T004 Failing tests first
- `tests/plan_approval.rs` (own process): install fakes; `run_sequence(&A11yDriver::default(), ...)` with one act step (for example `a11y_launch`-style name in the registered act steps; read `driver_caps()` for a real act step name that fails fast without a display, or `user_notify`) asks once and denies when the fake says no, and no step ran; mode `none` asks nothing; read-only plan asks nothing. Use `ApprovalMode` requested `Some(None)`.
- `tests/common_steps.rs`: replace the `user_confirm`/`user_notify` "unsupported" asserts with: nothing installed gives `confirmed == false` / `acknowledged == false` (this file must not install anything), still `Ok`. A separate file `tests/human_steps_installed.rs` installs fakes and checks `confirmed`/`acknowledged` follow the fake and that title defaults to "handsfree" and timeout is `Duration::from_millis(timeout_ms)`.

### T005 Driver
- `driver.rs`: implement `begin_plan` as `hf_driver::human::approve_plan(self.steps(), calls, mode)`; update the trailing comment.
- `steps.rs`: `user_confirm` returns `UserConfirmStepOutput { confirmed }` from `human::confirm`; `user_notify` returns `acknowledged` from `human::notify`. Update their doc comments (a timeout means false).

### T006 App
- `crates/handsfree/src/gui.rs` (under `cfg(feature = "gui")`): two private functions `confirm_box` and `notify_box` matching `DialogFn`: `hf_gui::confirm(title, message, MessageLevel::Warning, timeout)` and `hf_gui::ask(title, message, MessageLevel::Info, MessageButtons::Ok, timeout) == Some(MessageDialogResult::Ok)`. `EguiGui::start` calls `hf_driver::human::install(confirm_box, notify_box)` first (ignore the bool, log a debug line when already installed). A test (cfg gui) asserts both functions coerce to `hf_driver::human::DialogFn`.

### T007 Docs
- `help/README.md`: replace "Record, Pause, Stop and the approval dialog are not available yet" with an accurate sentence (Record, Pause and Stop are not available yet) and add a short "Approval dialog" paragraph: when a plan that acts starts, one box lists the steps; Yes approves, No, closing the box or having no display denies; the box has no default button; a plan step can ask a question or tell you something; a timeout does not close a box (the late answer is ignored); not reachable from MCP yet. Remove the stale claim in the last paragraph that every action asks by default and passwords always ask, if it is not true of the code (it is not: say the approval layer for single steps is not built).
- `docs/drivers/README.md` line about approval of a sequence: say `begin_plan` of the accessibility driver asks once through the `human` hook.
- `docs/drivers/a11y/README.md`: plan hooks line and `user_confirm`/`user_notify` are implemented through `hf_driver::human`.

### T008 Gate
Run fmt, clippy and tests of `hf-driver`, `hf-driver-a11y`, `handsfree`; report results.

## Definition of Done
Tests and gates pass; docs match the code; no change to any Cargo.toml except the one path line.

## Reviewer guidance
Verify no `hf-gui`/`rfd` appears in `hf-driver*` manifests, default deny with nothing installed, help text matches behaviour.
