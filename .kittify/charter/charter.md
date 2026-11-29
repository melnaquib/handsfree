# Project Charter — Handsfree

<!--
Hand-authored, display-only companion to the authoritative
`.kittify/charter/charter.yaml`. It is NEVER a charter-resolving input and
`charter generate` never overwrites it. Policy lives in `charter.yaml`; this
file holds the rationale. Source answers: `.kittify/charter/interview/answers.yaml`.
-->

Help AI help you. Handsfree lets any LLM observe and operate a computer's UI
through one MCP server, safely and with an audit trail: visual UI first, app
APIs second. See [README.md](../../README.md) Goals and Non-goals.

## Single sources of truth
This charter points at the project docs; it does not restate them. When a doc
and this file disagree, the doc wins and this file gets fixed.

| Topic | Source |
|---|---|
| Goals, non-goals, licence (Apache-2.0) | `README.md` |
| Working rules | `CONTRIBUTING.md` |
| Tech stack and target platforms | `docs/tech-stack/README.md` |
| Decisions | `docs/adr/` (ADR 0002, 0003, 0006) |
| Permissions and kill switch | `docs/security/permissions.md` |

## Code and quality
- Spec first (Spec Kitty mission), then types, then a failing test, then the
  implementation. No behavior change without a test.
- `make quality-gate` (fmt, clippy `-D warnings`, full tests) passes before
  review and merge. UI-automation tests are excluded from it: they drive the
  real desktop and run only on the remote test machine.
- Done means run: a GUI or tray change is finished only after it was started
  on a real desktop and the result was seen. Nothing the user needs sits behind
  a `cfg` the quality gate does not build.
- Library first: start from the library's own example, do not wrap its types;
  see `docs/tech-stack/gui.md`.
- No `unwrap`/`expect` in non-test code, enforced by clippy.
- The stack is whatever `docs/tech-stack/README.md` says. A new crate or
  dependency needs the owner: tell them, give a 2–4 option comparison
  (features, maintenance, license, size, fit) and wait for their choice.
- No numeric coverage target and no global latency target. Execution limits come
  from the ADRs.

## Safety: an unapproved action is the costliest failure
- Default deny for input and screen reads. Anything that acts needs an approval
  path the model cannot self-approve. The kill switch stops all actions.
- Every executed step is audited with data minimisation. Logs carry a run id and
  never secrets.
- Safety invariants allow no exceptions. No bypass of OS security: report limits
  instead.
- Every step goes through the one enforcement path (validation, gates, default
  deny, audit), including inside FSM, decision-tree and structured paradigms
  (ADR 0006). A new paradigm needs an ADR.

## Platform and deployment
Runs locally, with no cloud dependency; remote access is opt-in. The Makefile
`deploy` target and the pmcp Lambda/Cloudflare reference docs are template
boilerplate and not binding.

## Process
- The owner approves. Each work package is independently reviewed for spec
  fidelity and intact safety invariants. When a second maintainer joins, merges
  need an approver other than the author.
- A design choice with real alternatives gets an ADR. Accepted ADRs are never
  edited, only superseded. Charter changes that come from a decision cite the ADR.
- Docs are part of the change: update `help/` and the docs index when a doc
  is added, moved or removed.
- Charter changes go through `/spec-kitty.charter` and are committed.
- Exceptions need the owner's approval and are recorded with scope and expiry.
  Safety invariants are never excepted.

## Doctrine
All built-in directives are active (26), plus one project-local styleguide in
`.kittify/doctrine/styleguide/`:
- `rust-conventions`: Rust coding rules for this project, adapted from the opt-in
  `rust` pack in spec-kitty-open-packs. The stack itself stays defined only in
  `docs/tech-stack/README.md`.

Fetch it on demand with
`spec-kitty charter context --include styleguide:rust-conventions`. The packs
themselves are not installed: they target a newer artifact schema than Spec Kitty
3.2.7 accepts. The project-specific safety rules above remain policy of this
project, not yet extracted into project-local doctrine.
