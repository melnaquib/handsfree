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

- Parts: role, attribute match (`=`, `~=` regex, `^=` prefix), state, child (`>`), descendant (space), union (`,`), `:nth`, `:first`.
- Invalid selectors fail with an error naming the position.
- Selection is separate from shaping: a `fields` list chooses what each node returns.
- Exact grammar follows the pinned xa11y version; differences are listed here when found.

## Read rules

- Depth, node count and bytes are clamped to hard caps. A cut result carries `truncated`, never silent.
- Ids are typed (window, node) and carry a snapshot generation; a stale id is rejected.
- Password values are redacted. Regexes are linear-time.
- Compact output by default (empty fields omitted); a `verbose` switch gives everything.
- Reads need no approval; anything that acts goes through the one enforcement path ([permissions](../../security/permissions.md)).
