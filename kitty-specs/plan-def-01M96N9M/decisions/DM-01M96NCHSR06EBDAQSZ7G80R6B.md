# Decision Moment `01M96NCHSR06EBDAQSZ7G80R6B`

- **Mission:** `plan-def-01M96N9M`
- **Origin flow:** `specify`
- **Slot key:** `specify.node_shape`
- **Input key:** `node_shape`
- **Status:** `resolved`
- **Created:** `2026-12-06T21:50:29.688722+00:00`
- **Resolved:** `2026-12-06T21:50:31.334547+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

What shape do the body nodes take?

## Options

_(none)_

## Final answer

A Node enum tagged by kind with four variants: step, sequence, loop, branch; each carries its own struct. A branch is cond/then/else; a loop is body plus optional cond and max_passes.

## Rationale

Serde internally tagged enums give a plain JSON form and a schema; blocks nest by holding Vec<Node>.

## Change log

- `2026-12-06T21:50:29.688722+00:00` — opened
- `2026-12-06T21:50:31.334547+00:00` — resolved (final_answer="A Node enum tagged by kind with four variants: step, sequence, loop, branch; each carries its own struct. A branch is cond/then/else; a loop is body plus optional cond and max_passes.")
