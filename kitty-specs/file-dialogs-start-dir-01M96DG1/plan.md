# Implementation Plan: File dialogs, optional start directory

**Branch**: `feat/file-dialogs-start-dir` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/file-dialogs-start-dir-01M96DG1/spec.md`

Branch contract: current branch `feat/file-dialogs-start-dir`; planning base `feat/file-dialogs-start-dir`; final merge target `feat/file-dialogs-start-dir` (the owner merges into `main` locally).

## Summary

Extend the private `file_dialog(title, filters)` helper in `crates/hf-gui/src/dialog.rs` with `start_dir: Option<&Path>` that calls `set_directory` when `Some`. The three public functions gain `start_dir: Option<&Path>` after `filters`, before `timeout`, and pass it on.

## Technical Context

**Language/Version**: Rust (workspace toolchain). **Dependencies**: `rfd` 0.18, nothing new.
**Testing**: `dialog_tests.rs`; `rfd::FileDialog` derives `Debug`, so the test checks that the directory shows up (or not) in the debug output. Signatures by function-pointer coercion.

## Charter Check

| Rule | Status |
|---|---|
| New dependency or feature needs the owner | none |
| Plain functions, no new types | yes |
| Tests first | WP01 starts with the failing tests |
| Docs with change | module docs, gui.md |

## Design

- `fn file_dialog(title: &str, filters: &[(&str, &[&str])], start_dir: Option<&Path>) -> rfd::FileDialog`
- `pick_file(title, filters, start_dir, timeout)`, `pick_files(title, filters, start_dir, timeout)`, `save_file(title, file_name, filters, start_dir, timeout)`.
- No validation of the directory (see decision ledger).

## Project Structure

```
crates/hf-gui/src/dialog.rs        helper + three signatures + docs
crates/hf-gui/src/dialog_tests.rs  tests
docs/tech-stack/gui.md             mention
```

## Complexity Tracking

None.
