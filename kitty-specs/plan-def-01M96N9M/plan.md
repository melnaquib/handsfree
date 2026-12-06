# Implementation Plan: Plan definition data types

**Branch**: `feat/plan-def` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `kitty-specs/plan-def-01M96N9M/spec.md`

Branch contract: current branch `feat/plan-def`; planning base `feat/plan-def`; final merge target `feat/plan-def` (the owner merges into `main` locally).

## Summary

Add the data types of a plan definition to `hf-driver`: `PlanDef`, `Node` (step, sequence, loop, branch), `StepSpec` and `StepId`, with serde and schemars, plus a function that assigns positional ids. Nothing is loaded into a `Plan`.

## Technical Context

**Language/Version**: Rust (workspace toolchain)
**Primary Dependencies**: `serde`, `serde_json` (already in `hf-driver`), `schemars` 1.0 (workspace dependency, new edge for `hf-driver`), `thiserror` (already), `hf-core::Expr`
**Testing**: unit tests in `plan_def_tests.rs` (`#[path]` module, the repo's pattern)
**Constraints**: `unwrap_used` and `expect_used` are denied outside tests; no change to `plan.rs`, `Run`, `SequencePlan` or the MCP tools

## Charter Check

| Rule | Status |
|---|---|
| New dependency needs the owner | none new to the workspace; one `schemars` edge for hf-driver, flagged |
| Tests first | WP01 starts with failing tests |
| Docs with change | `docs/drivers/plan-def.md` and a README link in WP02 |
| Out of scope | `from_def`, any conversion, touching Plan/Run/SequencePlan or the plan MCP tools |

## Design

### hf-core

- `Expr` gains `Serialize` (derive only).

### hf-driver `plan_def.rs` (declared `mod plan_def;`, items re-exported from `lib.rs`)

- `StepId`: `Vec<Segment>` with `Segment { number: u32, pass: Option<u32> }`, both at least 1. Text form `n[#p](.n[#p])*`. `FromStr`/`Display`; serde as string; manual `JsonSchema` (string, pattern `^[1-9][0-9]*(#[1-9][0-9]*)?(\.[1-9][0-9]*(#[1-9][0-9]*)?)*$`). `child(n)`, `with_pass(n)` (sets the pass of the last segment), `depth()`, `parent()`, `segments()`. `StepIdError` (thiserror): `Empty`, `EmptySegment`, `Zero`, `LeadingZero`, `BadChar`, `BadPass`, `TooLarge`, each carrying the text.
- `PlanDef { id, rev: u64, name, descr, steps: Vec<Node> }`.
- `Node` enum, `#[serde(tag = "kind", rename_all = "snake_case")]`: `Step(StepSpec)`, `Sequence(SequenceDef)`, `Loop(LoopDef)`, `Branch(BranchDef)`.
- `SequenceDef { title, descr, steps }`, `LoopDef { title, descr, cond: Option<Expr>, max_passes: Option<u32>, body }`, `BranchDef { title, descr, cond: Expr, then, else_ (renamed "else") }`.
- `StepSpec` as in FR-002; `Approval { Inherit, Ask }`, `Danger { Safe, Caution, Dangerous, Critical }` (derive `Ord`).
- `assign_ids(&PlanDef) -> Vec<(StepId, &Node)>`, also `PlanDef::step_ids()`. Pre-order walk; children numbered from 1; branch: `then` then `else`.
- All types `deny_unknown_fields`; members with a default are `#[serde(default)]` and left out when empty.

### Docs

`docs/drivers/plan-def.md`, one link line in `docs/drivers/README.md`. Bead hf-coy.7 notes.

## Project Structure

```
crates/hf-core/src/expr.rs (+ Serialize)
crates/hf-driver/Cargo.toml (+ schemars)
crates/hf-driver/src/{plan_def.rs, plan_def_tests.rs, lib.rs}
docs/drivers/{plan-def.md, README.md}
```

## Complexity Tracking

None.
