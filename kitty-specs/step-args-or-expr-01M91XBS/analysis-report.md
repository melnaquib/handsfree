---
schema_version: 1
artifact_type: spec-kitty.analysis-report
command: /spec-kitty.analyze
mission_slug: step-args-or-expr-01M91XBS
mission_id: 01M91XBSQ4W74B2DGF7HK6DC08
generated_at: '2026-12-05T20:47:20.164403+00:00'
analyzer_agent: unknown
input_artifacts:
  spec.md:
    path: kitty-specs/step-args-or-expr-01M91XBS/spec.md
    sha256: 14dcc20cf531e7b2b6b135f2c3e6d19dedbaf9c038855f9198eef7960c9ac8c1
  plan.md:
    path: kitty-specs/step-args-or-expr-01M91XBS/plan.md
    sha256: 830b3e0b6ac108c2d7addbb5b60670ee22ceeeb9f3611b6f30a15d4f986fd1c0
  tasks.md:
    path: kitty-specs/step-args-or-expr-01M91XBS/tasks.md
    sha256: 3d8164c8d901d1898c5157501f3c7865fd4da0053ccd946240a122e5841752d6
  charter:
    path: .kittify/charter/charter.yaml
    sha256: 6a0aed7361738625bc64f10d926dc48cd58b689a74ca20ed559e313788bfaaca
verdict: ready
issue_counts:
  high: 0
  medium: 2
  low: 3
  critical: 0
  info: 0
findings:
- id: A1
  severity: medium
  category: coverage
  summary: Edge case 'an Expr sent as a direct argument value is rejected' has a test only for Target (T011); no test covers a plain-typed argument such as depth.
- id: A2
  severity: medium
  category: underspecification
  summary: WP03 T010 leaves the xa11y root for resolving a selector string open; the done criterion of WP03 depends on it and no fallback is named.
- id: A3
  severity: low
  category: coverage
  summary: C-003 (other beads must not use OrExpr) and SC-004 (zero OrExpr or PlanExpr in step inputs) have no task or check.
- id: A4
  severity: low
  category: inconsistency
  summary: OrExpr stays in hf-core, unused, while the spec says to avoid it; no task removes or marks it.
- id: A5
  severity: low
  category: ambiguity
  summary: WP prompts are shorter than the 200-line guideline; the macro and root decisions rely on the implementer reading plan.md and research.md.
---

## Specification Analysis Report

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| A1 | Coverage | MEDIUM | spec.md edge cases; WP03 T011, WP04 T014 | Direct Expr as a plain argument is only tested for Target | Add one assertion to WP04 T014: a call with an Expr object for `depth` fails as an invalid argument |
| A2 | Underspecification | MEDIUM | plan.md R6; WP03 T010 | Selector root unknown | Keep T010 first; if xa11y has no system-root locator, iterate `App::list_with` and merge matches, error on several |
| A3 | Coverage | LOW | spec.md C-003, SC-004 | No check | Reviewer checks with `grep -rn "OrExpr\|PlanExpr" crates/hf-driver-a11y crates/hf-driver-macros` |
| A4 | Inconsistency | LOW | hf-core `or_expr.rs` | Unused type remains | Leave it; note it for the evaluator mission |
| A5 | Ambiguity | LOW | tasks/WP*.md | Short prompts | Acceptable: each subtask names files and tests |

**Coverage Summary Table:**

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 one shared input macro | yes | T006, T007 | |
| FR-002 run_cxt added | yes | T005, T006, T015 | |
| FR-003 override map | yes | T001, T002 | |
| FR-004 schema shows overrides | yes | T004, T009, T014 | |
| FR-005 overrides ignored | yes | T014 | |
| FR-006 Expr member validation | yes | T001 | by deserialization |
| FR-007 Target string | yes | T011, T012, T013 | |
| FR-008 existing steps converted | yes | T015, T016, T017 | |
| FR-009 docs | yes | T003, T018, T019, T020 | |
| FR-010 more kinds | yes | T003 | |
| NFR-001 no regression | yes | T017 | |
| NFR-002 clear errors | yes | T005 | |
| NFR-003 run_cxt last | yes | T009, T014 | |

**Charter Alignment Issues:** none. Test-first (034), locality (024), living documentation (037) and targeted staging (033) are in the WP prompts.

**Unmapped Tasks:** none.

**Metrics:**

- Total Requirements: 10 FR, 3 NFR, 4 C
- Total Tasks: 20 in 5 work packages
- Coverage %: 100% of FR and NFR
- Ambiguity Count: 1
- Duplication Count: 0
- Critical Issues Count: 0

## Next Actions

No critical or high findings; the verdict is ready. Implementation may start. A1 is cheap to fold into WP04 T014 while implementing.
