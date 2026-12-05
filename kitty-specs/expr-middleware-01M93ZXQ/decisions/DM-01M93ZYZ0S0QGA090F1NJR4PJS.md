# Decision Moment `01M93ZYZ0S0QGA090F1NJR4PJS`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.scope.mission-scope`
- **Input key:** `scope`
- **Status:** `resolved`
- **Created:** `2026-12-05T20:57:35.514025+00:00`
- **Resolved:** `2026-12-05T20:58:01.550305+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What is in scope for this mission?

## Options

- Evaluator trait, registry, middleware, key validation, xa11y selector and stable_id evaluators; cel, xa11y_app, xa11y_pid and batch steps later
- Everything in the bead
- Other

## Final answer

Evaluator trait, one-evaluator-per-scheme registry, the args_overrides middleware, key validation, clear errors and tests with fake evaluators first; the xa11y_selector and xa11y_stable_id evaluators second. cel, xa11y_app, xa11y_pid and the batch steps nodes_trees and nodes_infos are follow-ups. No OrExpr or PlanExpr.

## Rationale

Owner defaults for hf-coy.5.

## Change log

- `2026-12-05T20:57:35.514025+00:00` — opened
- `2026-12-05T20:58:01.550305+00:00` — resolved (final_answer="Evaluator trait, one-evaluator-per-scheme registry, the args_overrides middleware, key validation, clear errors and tests with fake evaluators first; the xa11y_selector and xa11y_stable_id evaluators second. cel, xa11y_app, xa11y_pid and the batch steps nodes_trees and nodes_infos are follow-ups. No OrExpr or PlanExpr.")
