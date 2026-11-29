# Contributing

For humans and coding agents. Start with [docs/README.md](docs/README.md).

## Rules

1. **Spec first, then types, then tests, then code (TDD).** Start from the spec (a Spec Kitty mission), define the types, write a failing test, then the implementation. No behavior change without a test.
2. **Never run UI-automation tests on your dev machine.** They drive the real desktop. Write them locally and run them on the remote test machine only.
3. **Safe by default.** Read-only, allowlisted, default deny. Anything that acts needs an approval path. The model can never approve itself or trip the kill switch. See [docs/security/](docs/security/).
4. **Audit every action.** Each step that runs is recorded, with data minimisation: no screen content or secrets in logs beyond what is needed.
5. **Log and trace enough to debug a run.** Use `tracing` with a run id on every span. Errors carry context. No `println!` in library code.
6. **Document what you ship.** Update the user docs in [help/](help/) and the docs index when you add, move or remove a doc.
7. **Record decisions.** A design choice with real alternatives gets an ADR, copied from [docs/adr/0000-template.md](docs/adr/0000-template.md). Never edit an accepted ADR's decision; supersede it.
8. **New crates and dependencies need the owner's approval.** Prefer the stdlib or what is already used.

## Before you submit

- `cargo fmt` and `cargo clippy` are clean.
- Tests are written and compile (`cargo test --no-run`).
- Docs and the ADR index are updated if needed.
- A GUI or tray change was run on a real desktop and the result was seen. A build behind a `cfg` the gate does not compile is not done.
- The GUI follows [GUI principles](docs/tech-stack/gui.md): library first, plain functions, brand from `hf-brand`.
- Tests over about 40 lines are in a flat `<name>_tests.rs` beside the code; smaller ones stay inline.
- The change does one thing.
