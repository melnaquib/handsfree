# Decision Moment `01M944TPJSV967STQKCF1K62K2`

- **Mission:** `expr-middleware-01M93ZXQ`
- **Origin flow:** `specify`
- **Slot key:** `specify.built-design`
- **Input key:** `built-design`
- **Status:** `resolved`
- **Created:** `2026-12-05T22:22:38.681851+00:00`
- **Resolved:** `2026-12-05T22:22:40.442400+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

Does the mission keep an evaluator registry, a per-scheme evaluator trait and its own override middleware?

## Options

_(none)_

## Final answer

No. One CoordMiddleware for the whole server holds the DriverHooks of every driver (id, step_turn, eval_overrides, report_progress). The driver owns override evaluation inside eval_overrides. This supersedes the earlier decisions on placement, order, evaluator registry and the separate middleware. First slice built in commits dce0dde, 75bedfd, 2db006c.

## Rationale

Owner design, now built; documents rewritten to match.

## Change log

- `2026-12-05T22:22:38.681851+00:00` — opened
- `2026-12-05T22:22:40.442400+00:00` — resolved (final_answer="No. One CoordMiddleware for the whole server holds the DriverHooks of every driver (id, step_turn, eval_overrides, report_progress). The driver owns override evaluation inside eval_overrides. This supersedes the earlier decisions on placement, order, evaluator registry and the separate middleware. First slice built in commits dce0dde, 75bedfd, 2db006c.")
