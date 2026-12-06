# Implementation Plan: File dialogs, pick and save

**Branch**: `feat/file-dialogs` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/file-dialogs-01M96A8N/spec.md`

Branch contract: current branch `feat/file-dialogs`; planning base `feat/file-dialogs`; final merge target `feat/file-dialogs` (the owner merges into `main` locally).

## Summary

Add `pick_file`, `pick_files` and `save_file` to `crates/hf-gui/src/dialog.rs` next to `ask` and `confirm`. A private pure helper `filter_extensions` normalises one filter's extensions, and a private `file_dialog(title, filters)` builds the `rfd::FileDialog`. Each public function builds the dialog, then runs the blocking call through the existing `wait` helper. Re-exported from `lib.rs` next to `ask` and `confirm`.

## Technical Context

**Language/Version**: Rust (workspace toolchain)
**Primary Dependencies**: `rfd` 0.18 (already a workspace dependency, default features); nothing new
**Testing**: unit tests in `dialog_tests.rs` for `filter_extensions`, for `wait` returning `None` with a `Option<PathBuf>` result type, and that the public functions have the expected signatures (function-pointer coercion). No test opens a dialog.
**Target Platform**: Linux (xdg-portal), Mac, Windows through rfd
**Constraints**: `rfd::FileDialog` is `Send`; the blocking call runs on a spawned thread when a timeout is set

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none added; no new rfd feature |
| Plain functions, no new types (docs/tech-stack/gui.md) | yes |
| Tests first | WP01 writes failing tests for `filter_extensions` first |
| Docs with change | tech-stack README row, gui.md function list |

## Design

- `pub fn pick_file(title: &str, filters: &[(&str, &[&str])], timeout: Option<Duration>) -> Option<PathBuf>`
- `pub fn pick_files(...) -> Option<Vec<PathBuf>>`
- `pub fn save_file(title: &str, file_name: &str, filters: &[(&str, &[&str])], timeout: Option<Duration>) -> Option<PathBuf>`
- `fn filter_extensions(exts: &[&str]) -> Vec<String>`: trim, strip a leading `*.` or `.`, drop empties.
- `fn file_dialog(title, filters) -> rfd::FileDialog`: set title, add each filter whose normalised extension list is not empty.
- `save_file` sets `set_file_name(file_name)` when it is not empty.
- Untested: the real dialogs (need a desktop); documented in the function docs and the final report.

## Project Structure

```
crates/hf-gui/src/dialog.rs        + three functions, two private helpers
crates/hf-gui/src/dialog_tests.rs  + tests
crates/hf-gui/src/lib.rs           re-export
docs/tech-stack/README.md, gui.md  mention
```

## Complexity Tracking

None.
