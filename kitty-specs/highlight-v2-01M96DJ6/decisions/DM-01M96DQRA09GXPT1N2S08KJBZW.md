# Decision Moment `01M96DQRA09GXPT1N2S08KJBZW`

- **Mission:** `highlight-v2-01M96DJ6`
- **Origin flow:** `specify`
- **Slot key:** `specify.settings-shape`
- **Input key:** `settings-shape`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:36:48.192803+00:00`
- **Resolved:** `2026-12-06T19:36:49.857743+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How are highlight settings stored and how do brand defaults apply?

## Options

_(none)_

## Final answer

[highlight] table: four colour strings (hex #RRGGBB or #RRGGBBAA, empty = brand default), border_thickness px (default 3, 1..=32), default_duration_ms (default 3000, 1..=600000). hf-config depends on hf-brand (path) to resolve a HighlightStyle.

## Rationale

Empty-means-default keeps the brand the single source of default colours and lets a brand change reach users who never edited the setting.

## Change log

- `2026-12-06T19:36:48.192803+00:00` — opened
- `2026-12-06T19:36:49.857743+00:00` — resolved (final_answer="[highlight] table: four colour strings (hex #RRGGBB or #RRGGBBAA, empty = brand default), border_thickness px (default 3, 1..=32), default_duration_ms (default 3000, 1..=600000). hf-config depends on hf-brand (path) to resolve a HighlightStyle.")
