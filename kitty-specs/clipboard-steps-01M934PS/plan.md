# Implementation Plan: Clipboard steps, copy and paste

**Branch**: `feat/clipboard-steps` | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/clipboard-steps-01M934PS/spec.md`

Branch contract: current branch `feat/clipboard-steps`; planning base `feat/clipboard-steps`; final merge target `feat/clipboard-steps` (the owner merges into `main` locally).

## Summary

Add the act steps `clipboard_copy` and `clipboard_paste` to `A11yDriver`. A new module `clipboard.rs` in `hf-driver-a11y` holds two small traits, `Clipboard` (get and set text) and `KeySender` (send a parsed chord), the real `ArboardClipboard`, a `NoKeys` sender that reports "no key input yet" until bead hf-vfj.4 provides one, the chord parser, the restore-delay function and the paste algorithm. The driver holds a `ClipboardPort` (the clipboard behind a mutex, the key sender, the delay function); tests build the driver with fakes. Inputs are plain JSON types (`String`, `Option<String>`), `run_cxt` last; no `OrExpr`.

## Technical Context

**Language/Version**: Rust 1.100.0
**Primary Dependencies**: new `arboard` 3 (owner-mandated by the bead; feature `wayland-data-control`, no image support); no other new crate
**Storage**: N/A
**Testing**: in-memory fake clipboard and fake key sender; no test touches the real clipboard (NFR-007)
**Target Platform**: Linux (X11, Wayland with data-control); Mac and Windows through arboard
**Constraints**: sync steps; the paste step blocks for the restore delay; limits on GNOME/Wayland documented, not worked around

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | arboard is named in the bead and the tech-stack docs; flagged in the report |
| Safety | act steps; the approval layer for act steps is not built in this branch (see docs/drivers/architecture.md "Not built yet"); the permissions row and the length-only approval text are documented for it |
| No secrets in logs | the text is never logged or put in an error; only its length |
| Tests first | WP01 writes the failing tests before the code |
| Docs with change | drivers README, a11y README, permissions.md, tech-stack README, help if it lists steps |

## Design

- `Chord { ctrl, shift, alt, meta, key }` parsed from `"ctrl+shift+v"`: case-insensitive, `+` separated, modifiers `ctrl|shift|alt|meta|super|cmd`, key is one ASCII letter or digit or `insert`. Anything else is `BadArgs` before the clipboard is touched.
- Paste algorithm (under the port mutex): validate size (1 MiB) and chord; read previous text (error means none); set text; send chord; wait `restore_delay(len)` (200 ms plus 2 microseconds per byte, at most 2 s); if the clipboard still holds our text and previous text exists, write it back; return `dispatched` and `restored`. A chord error still restores, then returns `Failed("no paste was made")`.
- Errors carry a cause, never the text. A clipboard open failure maps to `StepError::Failed`.
- Real clipboard: a fresh `arboard::Clipboard` per operation, so a missing display fails fast.
- Plan hints: copy `plan(changes_ui = false, uses_input = false, needs_focus = false)` with `safety(idempotent = true)`; paste uses the act defaults.

## Project Structure

```
crates/hf-driver-a11y/
├── Cargo.toml                 # + arboard
├── src/clipboard.rs           # traits, arboard impl, chord, delay, paste algorithm
├── src/clipboard_tests.rs     # unit tests (over 40 lines, flat file)
├── src/driver.rs              # holds the ClipboardPort; constructor with fakes
├── src/steps_act.rs           # four structs
├── src/steps.rs               # two steps
└── tests/tools.rs             # STEPS 15 -> 17
Cargo.toml                     # workspace dependency
docs/                          # drivers README, a11y README, permissions, tech-stack
```

## Implementation Concern Map

| ID | Concern | Spec |
|---|---|---|
| IC-01 | Clipboard and key traits, chord parser, size and delay rules | FR-006 to FR-009, FR-015, NFR-003, NFR-007 |
| IC-02 | Paste and copy algorithms, restore on failure | FR-001, FR-002, FR-005, FR-007, FR-010, FR-012, NFR-005, NFR-006 |
| IC-03 | Step structs and steps, tool list test | FR-003, FR-004, FR-011, SC-003, SC-006 |
| IC-04 | Docs | FR-013, FR-014 |

## Risks

- No key input exists yet: the real `clipboard_paste` fails after setting the clipboard (and restores) until hf-vfj.4 lands. Documented; the owner decides ordering.
- Linux clipboard ownership: text vanishes when the owner process exits; arboard keeps a thread alive and waits for managers on drop.
- A clipboard manager may record the pasted text; documented.
- No approval layer on act steps in this branch: the steps are act-tagged and documented for it.

## Complexity Tracking

No charter violations beyond the flagged dependency.
