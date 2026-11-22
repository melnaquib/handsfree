# Implementation Plan: Thin selector layer over xa11y

**Branch**: `feat/thin-selector-layer` | **Date**: 2026-11-21 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/thin-selector-layer-01M7ZW4N/spec.md`

Branch contract: current branch `feat/thin-selector-layer`; planning base `feat/thin-selector-layer` (cut from `feat/driver-a11y-read`); final merge target `feat/thin-selector-layer`; the current branch matches the target.

## Summary

Rewrite `hf-driver-a11y` so it wraps xa11y instead of re-implementing it. The driver holds an `Arc<dyn xa11y::Provider>`. Windows come from `App::list_with` and `App::windows`; a selector search is `Locator::new(provider, root, selector).elements()` (xa11y parses, matches, uses native fast paths, supports per-segment `:nth`); a tree listing is `Element::capture(CaptureOptions)` with our caps mapped to `max_depth` and `max_nodes`. The driver keeps only: typed ids with a snapshot generation (an id-to-`Element` table per generation), limit clamping, the byte cap, field shaping, password redaction, and the error type. Gate tests run on `xa11y::mock::build_provider()`; real-desktop tests stay `#[ignore]` and are run read-only on this machine with `DISPLAY=:0`.

Key decisions are in [research.md](research.md): drop the own backend trait (R1), searches through `Locator` (R2), trees through `capture` (R3), snapshot data plus `check_alive` for node info (R4), `text` only as a returned field (R5), no limit pushdown yet (R6).

## Technical Context

**Language/Version**: Rust 1.100.0 (pinned in `rust-toolchain.toml`), edition from the workspace
**Primary Dependencies**: `xa11y` `=0.16.1` as a normal dependency (already in `docs/tech-stack/README.md`, previously optional), plus `serde`, `serde_json`, `thiserror` already in the crate. Dev-dependency: `xa11y` with feature `test-support` (mock provider). No other new dependency.
**Storage**: N/A (in-memory id table per snapshot generation)
**Testing**: `cargo test` on xa11y's mock provider (no display); real-desktop tests `#[ignore]`d and run by hand with `DISPLAY=:0`; the mock cannot model a password element, so redaction is unit-tested on elements built with `ElementData::for_role`.
**Target Platform**: Linux first (AT-SPI2 through xa11y); Mac and Windows through the same provider API
**Project Type**: single workspace; one existing crate rewritten
**Performance Goals**: none set (charter: no global latency target)
**Constraints**: read only; no `unwrap`/`expect` in non-test code; caps (nodes, depth, bytes) enforced; passwords never returned; non-test source at most 1000 lines
**Scale/Scope**: about 500 lines of non-test source after the rewrite (from about 1700)

## Charter Check

*GATE: passed before research; re-checked after design.*

| Rule | Status |
|---|---|
| Spec first, then types, then a failing test, then code | Tasks order tests before code in each WP. |
| `make quality-gate` passes; UI tests excluded | Gate runs mock tests; desktop tests ignored. |
| No `unwrap`/`expect` outside tests | Errors map to `A11yError`. |
| New crate or dependency needs the owner | xa11y is the owner's tech-stack choice; only its dependency flag changes (optional to normal) and the `test-support` dev feature is added. No new crate. |
| Default deny; reads need no approval; anything acting goes through the one path | Read only; no action method is exposed. |
| Docs updated with the change | `docs/drivers/a11y/README.md` and `docs/help/README.md` (IC-04). |
| ADR conflicts | None. Tech stack "Platform APIs": a maintained cross-platform crate exists, so no own wrapper trait is needed. |

## Project Structure

```
crates/hf-driver-a11y/
├── Cargo.toml            # xa11y normal dep; dev-dep test-support
├── src/
│   ├── lib.rs            # re-exports
│   ├── error.rs          # A11yError (xa11y errors mapped)
│   ├── id.rs             # typed ids (kept)
│   ├── limits.rs         # caps and clamping (kept)
│   ├── model.rs          # WindowInfo, NodeInfo, Fields (kept; text stays a field)
│   ├── driver.rs         # A11yDriver: provider, id table, windows, node info
│   ├── shape.rs          # ElementData -> NodeInfo, redaction, fields
│   ├── search.rs         # selector search through Locator
│   ├── tree.rs           # bounded tree through Element::capture
│   └── query.rs          # optional typed filter builder -> selector string
└── tests/                # mock-provider tests; xa11y_real.rs (ignored)
```
Deleted: `selector.rs`, `filter.rs`, `fake.rs`, `backend.rs`, `xa11y_backend.rs`.

## Implementation Concern Map

| ID | Concern | Spec | Notes |
|---|---|---|---|
| IC-01 | Cargo, error mapping, driver skeleton with id table, windows listing and window info, delete backend trait, fake and xa11y backend | FR-004, FR-006, FR-010, C-001 | Start here. Tests on the mock provider. |
| IC-02 | Node info by id, shaping, redaction | FR-003, FR-007 | Redaction unit-tested on `ElementData::for_role` elements. |
| IC-03 | Selector search via `Locator`, caps on results, typed filter builder, delete own parser and matcher | FR-001, FR-002, FR-008, FR-010, NFR-002 | Compare driver results with xa11y direct. |
| IC-04 | Tree listing via capture with caps and `truncated`/`clamped`; real-desktop ignored tests; docs; run desktop tests with `DISPLAY=:0` | FR-005, FR-009, NFR-001, SC-004 | Last. |

IC-01 to IC-04 are sequential: they share `driver.rs` and `lib.rs`.

## Risks

- **Mock tree coverage**: the mock has no password field, table cells or links; those attribute classes are covered by comparing against xa11y's own matcher on the tables mock (`build_table_provider`) where available, and by unit tests of the grammar passthrough. If a class cannot be exercised, the real-desktop run covers what it can and the gap is listed in the report.
- **Snapshot data**: node info is the data captured when the id was issued; a changed element is not re-read. `check_alive` catches vanished elements. Documented (R4).
- **Epic 4 branch**: `feat/driver-a11y-actions` is built on the old API (`A11yBackend`); it will need a rebase. Out of scope here; listed in the report.
- **Capture default cost**: a capture reads the subtree; caps bound it.

## Engineering Alignment

Confirmed from the owner's request: xa11y selectors unchanged, thin layer, `text` not selectable, mock provider for the gate. Planning choices made from the docs without asking: no limit pushdown yet; global generation kept; typed filter reduced to a string builder.
