---
affected_files: []
cycle_number: 1
mission_slug: step-args-or-expr-01M91XBS
reproduction_command:
reviewed_at: '2026-12-05T21:06:51Z'
reviewer_agent: user
wp_id: WP05
---

# WP05 review feedback (cycle 1)

1. docs/drivers/step-macros.md, section "Target, Expr and argument overrides", under "Built (hf-core)": the bullet "Step inputs are plain JSON types: no Expr, OrExpr or marker inside them. An argument is replaced only through run_cxt.args_overrides, not by giving an Expr in its place in the step call." is not true in this lane: crates/hf-driver-a11y/src/target.rs still has `Target::Expr(Expr)` (WP03 removes it in another lane) and hf_core::OrExpr still exists. Move the bullet to the "Design (WP03 and WP04 ...)" list or reword it as design ("once WP03 lands, ..."), and keep the "Built" list to what exists in this lane.
Everything else passed: tests, clippy, fmt, generated step docs wording, contract links.
