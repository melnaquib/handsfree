# Requirements checklist: Thin selector layer over xa11y

- [x] Every FR has an ID, user story, priority and status.
- [x] NFRs have measurable thresholds (NFR-001: at most 1000 lines non-test source; NFR-002: 100% truncated flag; NFR-003: 0 mutating operations).
- [x] Constraints name the dependency pin, quality gate, no unwrap, read-only, epic 4 untouched.
- [x] Acceptance scenarios cover selector passthrough, errors from xa11y, trees, ids, redaction, real desktop.
- [x] Assumptions listed (global generation, v2 tickets hf-y0w.9 and hf-y0w.10, API removal, no limit pushdown).
- [x] No unresolved [NEEDS CLARIFICATION] markers.
- [x] Charter: default deny and read-only kept; no new dependency beyond the tech-stack's xa11y.
