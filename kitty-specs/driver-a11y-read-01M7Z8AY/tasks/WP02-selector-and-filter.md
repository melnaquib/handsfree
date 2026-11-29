---
work_package_id: WP02
title: Selector parser and filter matching
dependencies:
- WP01
requirement_refs:
- FR-005
- FR-006
- NFR-003
planning_base_branch: feat/driver-a11y-read
merge_target_branch: feat/driver-a11y-read
branch_strategy: Planning artifacts for this mission were generated on feat/driver-a11y-read. During /spec-kitty.implement this WP may branch from a dependency-specific base, but completed changes must merge back into feat/driver-a11y-read unless the human explicitly redirects the landing branch.
base_branch: kitty/mission-driver-a11y-read-01M7Z8AY
base_commit: c1b854e730eec7ed92117d3be39da0d602b8a726
created_at: '2026-11-21T14:39:22.863212+00:00'
subtasks:
- T007
- T008
- T009
- T010
phase: Phase 02
history: []
agent_profile: implementer-ivan
authoritative_surface: crates/hf-driver-a11y/src/
create_intent:
- crates/hf-driver-a11y/src/selector.rs
- crates/hf-driver-a11y/src/filter.rs
- crates/hf-driver-a11y/tests/selector.rs
execution_mode: code_change
owned_files:
- crates/hf-driver-a11y/src/selector.rs
- crates/hf-driver-a11y/src/filter.rs
- crates/hf-driver-a11y/tests/selector.rs
role: implementer
tags: []
task_type: implement
tracker_refs: []
---

# Work Package Prompt: WP02 – Selector parser and filter matching

## ⚡ Do This First: Load Agent Profile

Use the `/ad-hoc-profile-load` skill to load the agent profile specified in the frontmatter, and behave according to its guidance before parsing the rest of this prompt.

- **Profile**: `implementer-ivan`
- **Role**: `implementer`
- **Agent/tool**: `claude`

---

## Branch Strategy

- **Strategy**: single_branch (one execution lane per computed lane; worktrees come from `lanes.json`)
- **Planning base branch**: `feat/driver-a11y-read`
- **Merge target branch**: `feat/driver-a11y-read`

## Project rules that apply to every subtask

- Spec first, then types, then a failing test, then the implementation. Write each test before the code it covers.
- No `unwrap`/`expect` outside test code. Library errors use `thiserror`.
- Only `serde`, `serde_json`, `thiserror` (workspace) and optional `xa11y =0.16.1`. No regex or other crate.
- `make quality-gate` must pass. Real-desktop tests are `#[ignore]`d.
- Do not edit other crates. A one-line edit outside `owned_files` (workspace `Cargo.toml`, `lib.rs` `pub mod`) is allowed with a note in the Activity Log.
- Read first: `kitty-specs/driver-a11y-read-01M7Z8AY/spec.md`, `plan.md`, `research.md`, `data-model.md`, `docs/drivers/a11y/README.md`.

## Objectives & Success Criteria

Selector parser and filter matching (FR-005, FR-006, NFR-003). `cargo test -p hf-driver-a11y` passes; the selector forms in the spec are parsed and matched; errors name the position.

## Subtasks

### T007 – Selector AST and typed filter (test first)
`filter.rs`: `Selector{alternatives:Vec<Chain>}`, `Chain{steps:Vec<Step>,nth:Option<usize>}`, `Step{combinator:Combinator,compound:Compound}`, `Combinator{Descendant,Child}` (first step ignores it), `Compound{role:Option<String>,attrs:Vec<AttrTest>,states:Vec<String>}`, `AttrTest{attr:Attr(Name|Value|Text|Role),step:Step(Eq|Prefix|Suffix|Contains),value:String}`. Builder helpers: `Selector::role("button")`, `.name_eq("OK")`, `.child_of(..)`. Derive `Debug, Clone, PartialEq, Eq`.

### T008 – Parser (test first)
`selector.rs`: `parse(&str)->Result<Selector,SelectorError>`. Grammar is xa11y 0.16.1's (hf-y0w.7 follow-up): union `a, b`; compound `role|*` then `[attr step "v"]` (single or double quotes, no escapes; steps `=`, `^=`, `$=`, `*=`, the last three ignoring case); `:nth(n)` (1-based, last in the chain here). States and typed values are attributes (`[focused="true"]`, `[checked="on"]`, `[row="2"]`, `url`, `web_role`, ...), checked at parse time; `:state(x)` is refused with a hint. Errors carry the byte position and a message. Hand written scanner, no regex, linear time. Tests: each form and attribute class, each error with its position, `button[name='OK']` equals `Selector::role("button").name_eq("OK")`.

### T009 – Matching (test first)
`filter.rs`: `Selector::matches(path:&[MatchNode], node:&MatchNode)->bool` where `MatchNode<'a>{role,name,value,text,states}` and `path` is ancestors root-first; a chain matches when its last compound matches the node and earlier steps match ancestors per their combinators (descendant: any ancestor, child: parent). `:nth` handled by the caller (driver counts matches per chain). Case-sensitive. Tests over hand-built paths for child, descendant, union, state.

### T010 – Linear-time test
Test with a 10k-character selector (many alternatives) and a 10k-node wide path parses and matches fast (assert it completes; no timing assert beyond a generous bound).

## Definition of Done

`cargo test -p hf-driver-a11y` passes; the selector forms in the spec are parsed and matched; errors name the position. `make quality-gate` passes; no unrequested dependency.

## Activity Log

- 2026-11-21T17:08:01Z – claude – shell_pid=90953 – Follow-up hf-y0w.7 after acceptance: selector grammar aligned with xa11y 0.16.1 (commit cdaa244 on lane-d); states are attributes, :state(x) refused, substring steps ignore case.
