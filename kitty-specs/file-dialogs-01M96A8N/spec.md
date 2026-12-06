# Mission Specification: File dialogs, pick and save

**Mission Branch**: `feat/file-dialogs`  
**Created**: 2026-12-06  
**Status**: Draft  
**Input**: User description: "Add pick_file, pick_files and save_file as plain functions next to ask and confirm in hf-gui, over rfd::FileDialog. No new types. Needed by the planned recording and replay features. Bead hf-kkz.12."

## Domain Language

- **File dialog**: the native OS box (`rfd::FileDialog`) in which the human chooses existing files to open or a path to save to.
- **Filter**: a name and a list of file extensions, written `(&str, &[&str])`, for example `("Recording", &["json"])`. Extensions are given with or without a leading dot or `*.`.
- **Cancelled**: the human closed the dialog without choosing.
- **Timed out**: nobody answered within the timeout; the dialog stays on screen but its late answer is ignored (same as `ask`).
- **Avoid**: "picker" or "chooser" types; the functions return plain `PathBuf` values.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Pick one file (Priority: P1)

Replay needs the human to choose a recording to open. The caller calls `pick_file` with a title, filters and an optional timeout and gets the chosen path.

**Why this priority**: the smallest useful dialog and the base of the other two.

**Independent Test**: not showable in tests; the pure parts (filter conversion, timeout path) are unit tested and the dialog is checked on a real desktop.

**Acceptance Scenarios**:

1. **Given** a human who chooses a file, **When** `pick_file` returns, **Then** it is `Some(path)` with that file.
2. **Given** a human who cancels, **When** `pick_file` returns, **Then** it is `None`.
3. **Given** a timeout and nobody answering, **When** the timeout passes, **Then** `pick_file` returns `None`.

---

### User Story 2 - Pick several files (Priority: P2)

A caller wants more than one file (for example several recordings). `pick_files` returns all chosen paths.

**Acceptance Scenarios**:

1. **Given** the human chooses three files, **Then** `pick_files` returns `Some` of three paths.
2. **Given** a cancel or a timeout, **Then** `None`.

---

### User Story 3 - Choose where to save (Priority: P1)

Recording needs the human to choose where to store a new recording, with a suggested file name. `save_file` returns the chosen path. The function does not create or write the file.

**Acceptance Scenarios**:

1. **Given** a suggested name `run.json` and the human confirms, **Then** `save_file` returns `Some(path)`.
2. **Given** a cancel or a timeout, **Then** `None`.

### Edge Cases

- A filter with no extensions (or only empty ones) is ignored, so it never shows an empty entry.
- An extension written `.json`, `*.json` or `json` means the same.
- No filters at all: every file is shown.
- A timeout of `None` waits without limit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `hf_gui::pick_file(title, filters, timeout) -> Option<PathBuf>` shows a native open dialog for one file.
- **FR-002**: `hf_gui::pick_files(title, filters, timeout) -> Option<Vec<PathBuf>>` shows a native open dialog for one or more files.
- **FR-003**: `hf_gui::save_file(title, file_name, filters, timeout) -> Option<PathBuf>` shows a native save dialog with a suggested file name.
- **FR-004**: `None` means cancelled or timed out; the caller cannot and need not tell them apart.
- **FR-005**: Filters are plain `&[(&str, &[&str])]`; extensions are normalised (leading `*.` or `.` removed) and filters left with no extension are dropped. The conversion is a pure function.
- **FR-006**: The three functions run the blocking call through the same timeout helper as `ask` and `confirm`, so any thread may call them.
- **FR-007**: No new type, no new crate and no new `rfd` feature.
- **FR-008**: Every new public item is documented; `docs/tech-stack/README.md` and `docs/tech-stack/gui.md` mention the functions.

### Non-Functional Requirements

- **NFR-001**: Unit tests cover filter normalisation and the timeout path; nothing opens a real dialog in a test.
- **NFR-002**: `cargo clippy -p hf-gui --all-targets -- -D warnings` and `cargo test -p hf-gui` pass.

## Success Criteria

- The three functions exist, compile, are documented and are tested to the extent a dialog allows.
- A caller on any thread can use them, with or without a timeout.

## Assumptions

- Native dialogs are checked on a real desktop by the owner; this branch could not show them.
- The recording and replay features that call these functions are separate beads.
