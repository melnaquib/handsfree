# 0006. FSM and decision tree are control paradigms in their own crates

* Status: accepted
* Date: 2026-11-12
* Deciders: Mustafa

## Context and Problem Statement

The `Paradigm` trait runs a flat step list (`run(driver, gate, steps)`). Finite-state machines and decision trees need branching on observed results, which a flat list cannot express. Every step must still get the same validation, gates, default deny and audit as today (ADR 0005). CEL (`handsfree-cel/1`, ADR 0002) is already the guard language.

## Considered Candidates

1. Extend the flat step list with branch steps: grows the core step schema, and mixes control flow into the validated step set.
2. Run FSM/tree logic outside the core and call drivers directly: bypasses gates and audit. Rejected.
3. Separate paradigm crates that own the structure and delegate every step list to `run_steps`: keeps one enforcement path.

## Decision Outcome

Chosen option: "Separate paradigm crates" (3), because it keeps one enforcement path. FSM and decision tree are control paradigms in their own crates, `hf-fsm-driver-a11y` and `hf-dtree-driver-a11y`.

* Every step goes through `run_steps`: same validation, gates, default deny and audit.
* Because `Paradigm` takes a flat step list, the crates expose `run_fsm` / `run_decision_tree` taking a structured spec. Each state or node step list is delegated to `run_steps` (Sequence).
* Transitions and branches are CEL (`handsfree-cel/1`) predicates over an event snapshot (`event`, `state`), evaluated by `mcp_handeye_core::cel_event`. They fail closed: any error is false.
* Approval steps stay denied inside these paradigms.
* The spec is validated at load time (CEL syntax, state/node references).
* Limits: max transitions and max depth bound every run.

## Consequences

* Pros: one enforcement path; no new bypass; predicates are pure and bounded (1024 chars, 100ms).
* Cons: two more crates; structured specs are a second input format.
* Follow-ups: spec formats and limit values per crate in their missions.

## Confirmation

Tests assert gate denial and audit records occur for steps run from states/nodes, and that predicate errors fail closed. Review when a third structured paradigm is added.

## Amendment: Structured paradigm (control statements)

`mcp_handeye_core::run_blocks::Structured` is a third paradigm behind the same `Paradigm` seam. It interprets `if`, `repeat` and `call` over nested blocks of steps, with CEL conditions (fail closed, syntax-checked at load) over `params`, `steps` and `event`. Leaf steps reuse the `Sequence` step logic, so gates, audit and run control apply to every nested step unchanged. Limits: repeat max default 100 (hard 1000), call depth 8, 1000 steps per run; `handlers.on_error` and `on_abort` blocks run once. `run_macro` uses it, with an optional `macros` map for `call`.
