---
work_package_id: WP01
title: GNOME extension, highlight client and doctor
dependencies: []
requirement_refs:
- FR-001
- FR-002
- FR-003
- FR-004
- FR-005
- FR-006
- FR-007
- FR-008
planning_base_branch: feat/gnome-highlight-overlay
merge_target_branch: feat/gnome-highlight-overlay
branch_strategy: Planning artifacts for this mission were generated on feat/gnome-highlight-overlay. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/gnome-highlight-overlay unless the human explicitly redirects the landing branch.
subtasks:
- T001
- T002
- T003
- T004
- T005
- T006
- T007
phase: Phase 1
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/handsfree/
create_intent:
- crates/handsfree/extension/metadata.json
- crates/handsfree/extension/extension.js
- crates/handsfree/src/highlight.rs
- crates/handsfree/src/highlight_tests.rs
- crates/handsfree/src/doctor.rs
- crates/handsfree/src/doctor_tests.rs
execution_mode: code_change
owned_files:
- crates/handsfree/extension/metadata.json
- crates/handsfree/extension/extension.js
- crates/handsfree/src/highlight.rs
- crates/handsfree/src/highlight_tests.rs
- crates/handsfree/src/doctor.rs
- crates/handsfree/src/doctor_tests.rs
- crates/handsfree/src/config.rs
- crates/handsfree/src/lib.rs
- crates/handsfree/src/main.rs
- crates/handsfree/src/error.rs
- docs/tech-stack/gui.md
- help/README.md
role: implementer
tags: []
task_type: implement
tracker_refs: []
---
# Work Package Prompt: WP01 - GNOME extension, highlight client and doctor

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch
- **Planning base branch**: `feat/gnome-highlight-overlay`
- **Merge target branch**: `feat/gnome-highlight-overlay`

## Project rules that apply to every subtask

- Test first (TDD). No `unwrap`/`expect` outside tests. No `println!` in library code (the doctor returns a report; `main` prints it). Every public item documented.
- No new crate or dependency (C-001). The client runs `gdbus` through `std::process::Command` behind a trait. Do not use `OrExpr`.
- Read first: `spec.md`, `plan.md`, `crates/handsfree/src/{config.rs,lib.rs,main.rs,error.rs}`, `docs/tech-stack/gui.md`, `help/README.md`.
- Edits to shared files (`config.rs`, `lib.rs`, `main.rs`, `error.rs`, docs) stay minimal: other agents work on sibling beads.
- `cargo fmt`, `cargo clippy -p handsfree --all-targets -- -D warnings`, `cargo test -p handsfree` must pass. A workspace clippy failure at `crates/hf-server-common/src/lib.rs:482` is pre-existing.
- Commit only your own files, with the repo's attribution lines.

## Objectives & Success Criteria

A GNOME Shell extension that draws a click-through rectangle and exports the Highlight D-Bus interface; a client and fallback in the binary; `handsfree doctor` installing the extension. Done when every test below passes and the docs state what was not tested on a real GNOME session.

## Subtasks

### T001 Failing tests first

In `highlight_tests.rs` and `doctor_tests.rs` (flat files beside the code, over 40 lines): `Rect::new` rejects zero and negative sizes; `GdbusHighlighter` builds exactly the argument list in the plan using a recording runner trait; a failed run maps to `HighlightError::Unavailable`; `Overlay` logs once per episode (count through a callback or a flag you can read, not by capturing tracing) and resets after a success; embedded `extension.js` contains the interface name, `Show`, `Hide`, `addTopChrome`, `affectsInputRegion: false` and `reactive: false`; `metadata.json` parses as JSON with the right uuid and shell versions (string checks, no new crate).

### T002 Extension files

`crates/handsfree/extension/metadata.json`: `uuid` `handsfree-highlight@melnaquib.github.io`, `name`, `description`, `shell-version` ["45","46","47","48"]. `extension.js`: ES module, `import St from 'gi://St'`, `Gio`, `Extension` from `resource:///org/gnome/shell/extensions/extension.js`, `Main` from `resource:///org/gnome/shell/ui/main.js`. On `enable()`: create the `St.Widget` (`reactive: false`, `can_focus: false`, `track_hover: false`, a CSS style with a 3px border and translucent fill, hidden), `Main.layoutManager.addTopChrome(widget, {affectsInputRegion: false, affectsStruts: false, trackFullscreen: false})`, and export the D-Bus interface with `Gio.DBusExportedObject.wrapJSObject(xml, impl)`, own the name `io.github.melnaquib.handsfree.Highlight` and export at `/io/github/melnaquib/handsfree/Highlight`. `Show(x, y, w, h)` sets position and size and shows; `Hide` hides. On `disable()`: unexport, unown the name, remove the chrome and destroy the widget. Keep the interface XML in one constant that the Rust side also mirrors in a test.

### T003 `highlight.rs`

`Rect { x, y, w, h: i32 }`, `Rect::new` validating; constants `BUS_NAME`, `OBJECT_PATH`, `INTERFACE`; `trait Highlighter { fn show(&self, r: Rect) -> Result<(), HighlightError>; fn hide(&self) -> Result<(), HighlightError>; }`; `trait CommandRunner` (run a program with args, return success or error text); `GdbusHighlighter<R: CommandRunner>` with `--timeout 2`; `SystemRunner`; `NoHighlight` (always `Unavailable`); `Overlay` wrapper that swallows errors and logs one `tracing::warn!` per episode mentioning `handsfree doctor`; `detect()` returning an `Overlay` over `GdbusHighlighter` when `XDG_CURRENT_DESKTOP` contains `GNOME`, otherwise over `NoHighlight`. `pub mod highlight;` in `lib.rs`.

### T004 `doctor.rs`

Embed with `include_str!("../extension/metadata.json")` and `extension.js`. `extension_dir(data_home)` returns `<data_home>/gnome-shell/extensions/<uuid>`; `data_home()` from `XDG_DATA_HOME` or `$HOME/.local/share`. `install_extension(dir, runner) -> Result<DoctorReport, DoctorError>` writes each file only when content differs, then runs `gnome-extensions enable <uuid>` through the runner (reuse `CommandRunner`; a missing tool or failure is reported, not fatal). `DoctorReport` has `changed: bool`, `enabled: bool`, and a `Display` giving the lines the user sees, including the log-out note when `XDG_SESSION_TYPE` is `wayland` (pass the session type in, do not read the environment inside the tested function).

### T005 CLI

`Command::Doctor` in `config.rs`, `parse_args` accepts `doctor`; update the doc comment and the existing test. `main.rs` runs the doctor and prints the report (stdout) and returns `EXIT_FAILURE` on error. Keep `show_window` exhaustive.

### T006 Docs

`help/README.md`: a short "Highlight overlay on GNOME" section (run `handsfree doctor`, log out and in on Wayland, enable in the Extensions app if needed). `docs/tech-stack/gui.md`: the design (D-Bus interface, why an extension, gdbus instead of zbus until approved, what is untested). Do not add rows to shared index tables unless a new doc file is created.

### T007 Gate

`cargo fmt`; `cargo clippy -p handsfree --all-targets -- -D warnings`; `cargo test -p handsfree`.

## Definition of Done

- All new public items documented; tests for FR-003, FR-004, FR-005, FR-006, FR-007 and NFR-002 (doctor twice) pass.
- Docs list the untested parts: GJS in a real Shell, click-through, stacking above fullscreen, Wayland log-out step.

## Risks and reviewer guidance

- The extension cannot run here: review the JS against the GNOME 45 extension API by reading. Check `reactive: false` and `affectsInputRegion: false`.
- Check the log is once per episode and carries no screen data.
