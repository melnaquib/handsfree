# Mission Specification: File dialogs, optional start directory

**Mission Branch**: `feat/file-dialogs-start-dir`  
**Created**: 2026-12-06  
**Status**: Draft  
**Input**: User description: "pick_file, pick_files and save_file get an optional start directory parameter, a plain Option<&Path>. Cancel and timeout stay undistinguished. No new crate or rfd feature. Bead hf-kkz.14, follow-up of hf-kkz.12."

## Domain Language

- **Start directory**: the folder in which a file dialog opens. `None` leaves the choice to the OS (its default or last used folder).
- **File dialog**: as in mission `file-dialogs-01M96A8N`: `pick_file`, `pick_files`, `save_file` over `rfd::FileDialog`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open a dialog in a chosen folder (Priority: P1)

Recording and replay know where recordings live. The caller passes that folder and the dialog opens there; passing `None` keeps today's behaviour.

**Independent Test**: the dialog cannot be shown in tests; the builder that applies the directory is unit tested through the dialog's debug output, and the signatures are checked by function-pointer coercion.

**Acceptance Scenarios**:

1. **Given** `Some(dir)` for `pick_file`, `pick_files` or `save_file`, **When** the dialog opens, **Then** it shows `dir`.
2. **Given** `None`, **Then** the dialog behaves as before this mission.
3. **Given** `save_file` with both a file name and a start directory, **Then** the dialog opens in the directory with the name suggested.

### Edge Cases

- A directory that does not exist or is not a directory is passed through; the OS dialog falls back to its default. No error, no validation.
- Cancel and timeout are still both `None`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `pick_file(title, filters, start_dir, timeout)` and `pick_files(title, filters, start_dir, timeout)` take `start_dir: Option<&Path>` after `filters` and before `timeout`.
- **FR-002**: `save_file(title, file_name, filters, start_dir, timeout)` takes `start_dir: Option<&Path>` after `filters` and before `timeout`; it combines with `file_name`.
- **FR-003**: `Some(dir)` is applied with `rfd::FileDialog::set_directory`; `None` changes nothing.
- **FR-004**: The directory is not validated or checked for existence.
- **FR-005**: Return types and the cancel/timeout meaning are unchanged.
- **FR-006**: No new type, crate or `rfd` feature; every changed public item documentation says what `start_dir` does.
- **FR-007**: `docs/tech-stack/gui.md` and the `dialog.rs` module docs mention the start directory.

### Non-Functional Requirements

- **NFR-001**: A unit test per behaviour (directory applied, none leaves it unset, signatures); nothing opens a real dialog.
- **NFR-002**: `cargo fmt`, `cargo clippy -p hf-gui --all-targets -- -D warnings` and `cargo test -p hf-gui` pass.

## Success Criteria

- All three functions accept the optional directory, are documented and tested as far as a dialog allows.

## Assumptions

- Dialogs are checked on a real desktop by the owner; this branch had no display.
- The signature change breaks callers; there are none in the workspace besides tests.
- Another mission (hf-coy.6) edits `dialog.rs` for async ask/confirm; this one touches only the three file dialog functions and their helper.
