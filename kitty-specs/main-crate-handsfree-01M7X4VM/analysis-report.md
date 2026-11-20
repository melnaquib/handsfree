---
schema_version: 1
artifact_type: spec-kitty.analysis-report
command: /spec-kitty.analyze
mission_slug: main-crate-handsfree-01M7X4VM
mission_id: 01M7X4VM70WQX9C1ZG6BV50GY6
generated_at: '2026-11-20T20:29:26.360786+00:00'
analyzer_agent: claude
input_artifacts:
  spec.md:
    path: kitty-specs/main-crate-handsfree-01M7X4VM/spec.md
    sha256: 5a557562ad7795af4457ebdd630d29d23d32c94f0cdd8fdd7ee04879628b5db4
  plan.md:
    path: kitty-specs/main-crate-handsfree-01M7X4VM/plan.md
    sha256: 96cedc1a6a6857f6bebe241ed685b55273f78780de099e581326a451c6ff863a
  tasks.md:
    path: kitty-specs/main-crate-handsfree-01M7X4VM/tasks.md
    sha256: fb7496c8477efee2ebd508c41a5a36f28116477b34d19571ba2082252263e082
  charter:
    path: .kittify/charter/charter.yaml
    sha256: 6a0aed7361738625bc64f10d926dc48cd58b689a74ca20ed559e313788bfaaca
verdict: blocked
issue_counts:
  high: 1
  critical: 0
  medium: 3
  low: 5
  info: 0
findings:
- id: A1
  severity: high
  category: inconsistency
  summary: 'NFR-003 (100% of log records carry the run id) cannot be met by the planned span-only mechanism: tasks spawned by pmcp and its HTTP stack do not inherit the span, and the WP02 test only covers tasks the code instruments itself.'
- id: A2
  severity: medium
  category: inconsistency
  summary: T014 claims a non-loopback HTTP address cannot be built through the public API, but T004 makes RunConfig::with_http_addr a public helper for tests.
- id: A3
  severity: medium
  category: coverage
  summary: 'FR-004 / SC-001 (same tool list over stdio and HTTP) is never compared in one test: T017 may degrade to checking a shared builder, and the process test only reads stdio.'
- id: A4
  severity: medium
  category: coverage
  summary: FR-008 names a stop signal as a shutdown trigger, but no task tests SIGINT or SIGTERM; T022 covers stdin EOF only.
- id: A5
  severity: low
  category: inconsistency
  summary: plan.md Technical Context lists the hf-server-common crate as a dependency in a garbled sentence, but no task depends on it.
- id: A6
  severity: low
  category: inconsistency
  summary: spec.md Assumptions still say the default port is chosen in planning and the README suggests 3000; the plan fixes 54321.
- id: A7
  severity: low
  category: coverage
  summary: C-002 (approved stack only) and C-004 (no new way to act) have no verifying task, and tokio and tracing are workspace dependencies not listed in the tech stack table.
- id: A8
  severity: low
  category: coverage
  summary: NFR-003's 'no secrets in logs' half has no test or review step.
- id: A9
  severity: low
  category: ambiguity
  summary: The process test binds fixed port 54321; another running instance, or lanes tested in parallel, would make it fail for a reason unrelated to the code.
---

## Specification Analysis Report

Mission `main-crate-handsfree-01M7X4VM`, branch `feat/main-crate-handsfree`. Charter checked: no MUST violation found.

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| A1 | Inconsistency | HIGH | spec.md NFR-003; plan.md R6; tasks/WP02 T009-T010 | Run id is attached only through a tracing span. Tasks spawned inside pmcp and its HTTP stack are not instrumented by us, so their records lack the field; the test instruments its own spawned task and would still pass. | Change the mechanism to put the run id on every event (a custom event formatter or layer reading a process-wide value set once) and test with a record emitted from an un-instrumented spawned task. Update plan R6, data-model RunId and WP02 T009/T010. |
| A2 | Inconsistency | MEDIUM | WP01 T004; WP03 T014; spec NFR-002 | The public test helper can set any address, so the loopback guarantee is not enforced where it matters. | Make `start_mcp_http` reject a non-loopback address with a StartError and test it; reword T014. |
| A3 | Coverage | MEDIUM | WP03 T017; WP04 T022; spec FR-004, SC-001 | Nothing compares the two tool lists. | In the T022 process test also query HTTP on the bound port and assert the tool names equal the stdio ones; make T017 state the fallback is only for unit scope. |
| A4 | Coverage | MEDIUM | spec FR-008; WP04 T021-T022 | Signal shutdown is implemented but untested. | Add a process test that sends SIGTERM (unix) and expects exit 0 and the port closed. |
| A5 | Inconsistency | LOW | plan.md Technical Context | Garbled dependency sentence. | Reword to list only `hf-handeye-core`. |
| A6 | Inconsistency | LOW | spec.md Assumptions | Stale default-port assumption. | Update to state port 54321, from the owner's draft settings. |
| A7 | Coverage | LOW | spec C-002, C-004; docs/tech-stack/README.md | No task checks the dependency list or tool surface; tokio and tracing are not in the stack table. | Add a review checklist line in WP04 (no new dependency, tool surface unchanged) and ask the owner whether to list tokio and tracing in the stack table. |
| A8 | Coverage | LOW | spec NFR-003; WP02 | Secrets-free logs not verified. | Add a reviewer line: no log call prints environment values or request bodies. |
| A9 | Ambiguity | LOW | WP04 T022 | Fixed port collision risk. | Note in T022 that a failure naming port 54321 in use means another instance runs; do not run lane test suites in parallel. |

**Coverage Summary Table:**

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 single executable | Yes | T001, T021 | |
| FR-002 MCP over stdio | Yes | T016, T022 | |
| FR-003 MCP over HTTP | Yes | T012, T013 | |
| FR-004 transports together, same tools | Partly | T017, T022 | A3 |
| FR-005 GUI start hook | Yes | T005, T006 | |
| FR-006 fixed defaults | Yes | T002, T004 | |
| FR-007 refuse unusable start | Yes | T015, T019, T022 | |
| FR-008 clean shutdown | Partly | T020, T021, T022 | A4 |
| FR-009 single source of defaults | Yes | T002 | |
| NFR-001 clean stdio stream | Yes | T011, T022 | |
| NFR-002 local by default | Partly | T012, T014 | A2 |
| NFR-003 traceable logs | Partly | T008-T010 | A1, A8 |
| C-001 naming exception | Yes | T001 | |
| C-002 approved stack only | No explicit task | | A7 |
| C-003 quality gate | Yes | T007, T018, T024 | |
| C-004 no new way to act | No explicit task | | A7 |
| C-005 no settings yet | Yes | T004 | |

**Charter Alignment Issues:** none. Spec-first and test-first ordering, no unwrap/expect, quality gate, docs update, owner-named crate and loopback default all hold.

**Unmapped Tasks:** T023 (docs) maps to the charter docs rule, not to a spec requirement. This is expected.

**Metrics:**

- Total Requirements: 17 (9 FR, 3 NFR, 5 C)
- Total Tasks: 24
- Coverage % (requirements with at least one task): 15 of 17 (88%); 12 of 17 fully covered
- Ambiguity Count: 1
- Duplication Count: 0
- Critical Issues Count: 0

## Next Actions

- One HIGH finding (A1) blocks implementation until the logging mechanism is changed in the plan and WP02. It is a text-level fix; no code exists yet.
- A2 to A4 are medium and are best fixed in the same pass (small edits to WP01, WP03 and WP04).
- A5 to A9 are low wording and checklist items.
- Suggested: edit `plan.md` R6 and `tasks/WP02-logging-with-run-id.md` for A1; edit WP03 T014/T017 and WP04 T022 for A2 to A4; then re-run `/spec-kitty.analyze`.
