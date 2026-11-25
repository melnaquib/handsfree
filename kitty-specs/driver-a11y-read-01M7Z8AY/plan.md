# Implementation Plan: Driver a11y: read

**Branch**: `feat/driver-a11y-read` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)

Branch contract: current branch `feat/driver-a11y-read`; planning base `feat/driver-a11y-read`; final merge target `feat/driver-a11y-read` (the owner merges that into `main`); the current branch matches the target.

## Summary

New workspace crate `hf-driver-a11y`. A platform-neutral trait `A11yBackend` exposes windows and nodes by opaque backend handles. `A11yDriver<B>` implements the reads on top: window info, node info, listing window trees and desktop-wide node searches, with limits, typed ids (snapshot generation), redaction, selector/filter and field shaping. `FakeBackend` (in-memory tree) tests everything in `make quality-gate`. A backend over xa11y `=0.16.1` sits behind feature `xa11y`; its real-desktop tests are `#[ignore]`d. See [research.md](research.md).

## Technical Context

**Language/Version**: Rust 1.100.0 (rust-toolchain.toml), workspace edition
**Primary Dependencies**: workspace `serde`, `serde_json`, `thiserror`; optional `xa11y =0.16.1` (feature `xa11y`, builds on this machine, MIT). No regex crate.
**Storage**: N/A
**Testing**: `cargo test --all-features`; fake backend; real-desktop tests `#[ignore]`d
**Target Platform**: Linux first (AT-SPI2 via xa11y); trait is platform neutral
**Project Type**: single workspace; one new library crate
**Performance Goals**: none beyond NFR-001 caps
**Constraints**: read-only; no unwrap/expect in non-test code; bounded output
**Scale/Scope**: about 1200 lines plus tests

## Charter Check

| Rule | Status |
|---|---|
| Spec first, types, failing test, code | Each WP starts with tests. |
| `make quality-gate` passes; UI tests excluded | Real-desktop tests `#[ignore]`. |
| No unwrap/expect outside tests | Errors are `A11yError`. |
| New crate/dependency needs the owner | Crate name deferred (C-001); xa11y is a tech-stack row; no regex crate. |
| Default deny; reads need no approval; acting goes through one path | Read only (NFR-002). |
| Docs with the change | docs/drivers/a11y and docs/help updated. |

## Project Structure

```
crates/hf-driver-a11y/
├── Cargo.toml
├── src/{lib.rs, error.rs, id.rs, model.rs, limits.rs, backend.rs, fake.rs,
│        selector.rs, filter.rs, driver.rs, xa11y_backend.rs (feature xa11y)}
└── tests/{read.rs, selector.rs, limits.rs, xa11y_real.rs (#[ignore])}
```

## Implementation Concern Map

| ID | Concern | Spec |
|---|---|---|
| IC-01 | Crate, error, ids with generation, model records, limits clamp, backend trait, fake backend | FR-001, FR-009, FR-011, FR-008 |
| IC-02 | Selector parser and filter matching with ancestors, positions in errors | FR-005, FR-006, NFR-003 |
| IC-03 | Driver reads: window info, node info, list window nodes, list nodes, fields, redaction, truncation | FR-002..FR-005, FR-007, FR-008, FR-010, NFR-001, NFR-002 |
| IC-04 | xa11y backend (feature), ignored real tests, docs/drivers/a11y and docs/help | FR-012, C-004 |

IC-02 and IC-04 can proceed in parallel after IC-01.

## Risks

- xa11y API drift (exact pin; backend isolated behind the trait).
- Staleness model: any desktop listing starts a new generation; ids of earlier generations are rejected. Documented.
- Crate name and selector grammar are deferred decisions.
