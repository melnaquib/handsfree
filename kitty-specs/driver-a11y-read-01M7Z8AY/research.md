# Research

- R1 xa11y 0.16.1 builds here; selectors are CSS-like (role, `[name='x']`, `^=`, `*=`, `>`, descendant, `:nth`); it has a mock provider. Used behind a trait so the pin can change.
- R2 Grammar is xa11y 0.16.1's (hf-y0w.7): states are attributes, no `:state(x)`, no escapes, substring steps ignore case. No regex: `~=` deferred (needs owner approval for a dependency); `=`, `^=`, `$=`, `*=` hand-written and linear.
- R3 Typed ids: `{generation, handle}`; backend handles are opaque strings; generation bumps on desktop listings.
- R4 Bounded output: depth, nodes, bytes clamped to hard caps, `truncated` flag (idea from computer-use-linux, design only).
