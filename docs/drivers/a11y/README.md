# Accessibility driver

Status: draft

The driver that reads and (later) operates desktop apps through the platform accessibility tree. Backend: xa11y (see [tech stack](../../tech-stack/README.md)); the driver depends only on its own trait, never on xa11y directly.

## Scope

| Area | Epic | Version | Supports |
|---|---|---|---|
| Read | Driver a11y: read (hf-y0w) | v0 | window info by id, node info by id, list windows nodes, list ui element nodes, limits and depth, typed ids |
| Observation ops | hf-y0w.6 | v0 | wait_for, read, assert, capture (on top of read) |
| Actions | Driver a11y: actions | v0 | focus, invoke, set value, click, typing, mouse, key, scroll; launch, approval later |
| Highlight | later | v1 | target node, colour presets |

Not in scope: pixel or vision reading (separate capture and vision drivers), app APIs (Qt, browser probes), bypassing OS accessibility permissions (limits are reported, never worked around).

## Platforms

Linux first (AT-SPI2 through xa11y; Wayland compositor window details are best effort). Mac and Windows follow through the same trait. A platform that lacks a capability reports "unsupported".

## Selector scheme

The driver inherits the selector scheme of the accessibility backend (xa11y: CSS-like selectors such as `button[name='OK']`) and exposes it as an optional selector string. A typed filter object is the core; the string is sugar for it, so both give the same result.

- Grammar (xa11y 0.16.1, the pinned version): role (snake_case or a platform role name; `*` for any), attribute match `[attr="v"]` with `=`, `^=` (prefix), `$=` (suffix), `*=` (contains), quoted with `'` or `"` and no escapes; child (`>`); descendant (space); union (`,`); `:nth(n)` (1-based). The substring operators ignore case; `=` does not. There is no regex.
- States are attributes, not pseudo-classes: `[enabled="true"]`, `[focused="true"]`, `[checked="on"]` (`on`, `off`, `mixed`), also `visible`, `active`, `focusable`, `selected`, `editable`, `modal`, `required`, `busy`, `password`, `expanded`, `minimized`, `maximized`, `fullscreen`. `:state(x)` does not exist and is refused with a hint.
- Other attributes: `role`, `name`, `value`, `text` (ours), `description`, numeric ones (`row`, `column`, `row_span`, `column_span`, `index`, `size`, `depth`, `row_count`, `column_count`, `heading_level`: `=` and a non-negative integer, counts also `"unknown"`), `header` (`column` or `row`), `hidden_reason`, `landmark_type`, `live`, `url`, `web_role`. Values of closed sets and numbers are checked when parsed. An attribute the node does not report matches nothing.
- Every window is a `window` node at the top of its tree, so `window button` works.
- Differences from xa11y: `:nth` applies to the whole chain and must be last (xa11y applies it per segment); `text` is an extra attribute; `window` pseudo-nodes are ours.
- Invalid selectors fail with an error naming the position.
- Selection is separate from shaping: a `fields` list chooses what each node returns.
- Exact grammar follows the pinned xa11y version; differences are listed here when found.

## Read rules

- Depth, node count and bytes are clamped to hard caps. A cut result carries `truncated`, never silent.
- Ids are typed (window, node) and carry a snapshot generation; a stale id is rejected.
- Password values are redacted. Regexes are linear-time.
- Compact output by default (empty fields omitted); a `verbose` switch gives everything.
- Reads need no approval; anything that acts goes through the one enforcement path ([permissions](../../security/permissions.md)).

## Implemented (crate `hf-driver-a11y`, mission driver-a11y-read)

- `A11yBackend` trait (read only: `windows`, `window_roots`, `node`), `FakeBackend` for tests, `Xa11yBackend` behind cargo feature `xa11y` (exact pin `=0.16.1`). Real-desktop tests are `#[ignore]`d and run only on the test machine.
- `A11yDriver`: `list_windows`, `window_infos`, `node_infos`, `list_window_nodes` (tree, or flat matches with a selector), `list_nodes` / `list_nodes_str` (desktop-wide).
- Ids are `g<generation>:<handle>`. `list_windows` and `list_nodes` start a new generation; older ids fail with a stale error. Listing the nodes of known windows stays in the generation.
- Limits: defaults depth 8 and 500 nodes; hard caps depth 32, 5000 nodes, 256 KiB per response, 50 000 nodes visited while searching. A cut result has `truncated`; reduced requests have `clamped`.
- Password values read `[redacted]` and their text is dropped; selectors see the redacted value too.
- Not wired to MCP yet (MCP Server epic). Observation ops (`wait_for`, `assert`) wait for the run engine.
