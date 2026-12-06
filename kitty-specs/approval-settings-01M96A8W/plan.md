# Implementation Plan: Approval timeout and sequence approval settings

**Branch**: `feat/approval-settings` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/approval-settings-01M96A8W/spec.md`

## Summary

Two settings join `hf_config::Run`: `approval_timeout_secs` (u64, default 120, greater than 0) and `sequence_approval` (`SequenceApproval`, default `at_start`). `Settings::validate` rejects a zero timeout. The settings dialog gets a drag value and a select in its Run card. `hf-driver` converts `SequenceApproval` into its `ApprovalMode`. `A11yDriver::with_approval(mode, timeout)` stores both, `sequence_approval()` returns the mode and `approval_timeout()` the timeout. `handsfree`'s `RunConfig` copies both from `Settings` and builds the driver. No new dependency.

## Technical Context

**Language/Version**: Rust, edition 2021 (workspace `Cargo.toml`)
**Primary Dependencies**: `serde`, `confy` (hf-config), `egui` and `egui_kittest` (hf-gui), `hf-driver`. All already present. No new dependency.
**Storage**: the confy settings file (TOML).
**Testing**: `cargo test` per crate; unit tests in `*_tests.rs` or `#[cfg(test)]`; the dialog with `egui_kittest`; tests first (directive 034).
**Target Platform**: Linux first.
**Project Type**: single Rust workspace (`crates/`).
**Constraints**: unknown keys stay an error, missing keys use defaults; no `OrExpr`; no `unwrap`/`expect` outside tests; the approval dialog is not wired here (hf-kkz.11).
**Scale/Scope**: about 5 touched source files plus tests and docs.

## Charter Check

- **Single sources of truth (024, 032):** defaults live in `Run::default` only; the mapping between the two enums lives in one `From` impl with a test that keeps their names in step. Pass.
- **Test-first (034), tests as scaffold (041):** each concern starts with a failing test. Pass.
- **Safety:** the default stays the safe `at_start`; a call can only tighten the configured mode; a zero timeout is refused. Pass.
- **Living documentation (037):** settings and driver docs change with the code. Pass.
- **Supply chain (051):** no dependency change. Pass.

Post-design re-check: unchanged.

## Project Structure

### Documentation (this mission)

```
kitty-specs/approval-settings-01M96A8W/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
└── tasks.md
```

### Source Code (repository root)

```
crates/hf-config/src/lib.rs            # SequenceApproval, Run fields, defaults, validate, tests
crates/hf-gui/src/settings_dialog.rs   # two rows in the Run card (+ settings_dialog_tests.rs)
crates/hf-driver/src/sequence.rs       # From<SequenceApproval> for ApprovalMode (+ test)
crates/hf-driver-a11y/src/driver.rs    # with_approval, approval_timeout, sequence_approval
crates/hf-driver-a11y/tests/           # approval settings test
crates/handsfree/src/config.rs         # RunConfig fields and a11y_driver()
docs/                                  # settings and driver docs
```

**Structure Decision**: `hf-config` cannot depend on `hf-driver` (the reverse edge exists), so it owns a small mirror enum and `hf-driver` converts (decision `specify.enum_location`).

## Complexity Tracking

No Charter Check violations.

## Implementation Concern Map

### IC-01 - Settings keys and validation

- **Purpose**: `SequenceApproval`, `Run.approval_timeout_secs`, `Run.sequence_approval`, `Run::approval_timeout()`, validation, tests for defaults, parsing, unknown keys, round trip.
- **Relevant requirements**: FR-001, FR-002, NFR-001
- **Affected surfaces**: `hf-config/src/lib.rs`
- **Risks**: `Run` is a struct literal in other crates? Check with a workspace build.

### IC-02 - Dialog

- **Purpose**: "Approval timeout (s)" drag value (1 to 86400) and a "Sequence approval" select in the Run card.
- **Relevant requirements**: FR-003
- **Affected surfaces**: `hf-gui/src/settings_dialog.rs`, its tests
- **Sequencing/depends-on**: IC-01
- **Risks**: shared file; keep the edit to the Run card, one test list entry.

### IC-03 - Driver and host

- **Purpose**: `From<SequenceApproval> for ApprovalMode`; `A11yDriver::with_approval`, `approval_timeout`, `Driver::sequence_approval` override; `RunConfig` fields and `a11y_driver()`.
- **Relevant requirements**: FR-004, FR-005, NFR-002
- **Affected surfaces**: the four crates above
- **Sequencing/depends-on**: IC-01
- **Risks**: `Inner` is `Default`-derived; the default timeout must be 120 s, so `Inner` needs a manual `Default`.

### IC-04 - Docs

- **Purpose**: list the keys in the docs that describe settings and the a11y driver.
- **Relevant requirements**: FR-006
- **Sequencing/depends-on**: IC-02, IC-03

## Open Items

None. Decisions are recorded in the decision ledger.
