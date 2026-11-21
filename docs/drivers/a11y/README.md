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

The driver is a thin layer over xa11y: a selector is a string that goes to xa11y unchanged. xa11y parses it, matches it (with native fast paths where the platform has them) and reports its own errors; the driver adds nothing to the grammar. An optional typed `Query` builder only composes the string.

- Grammar (xa11y 0.16.1, the pinned version): role (snake_case; `*` for any), attribute match `[attr="v"]` with `=`, `^=` (prefix), `$=` (suffix), `*=` (contains), quoted with `'` or `"` and no escapes; child (`>`); descendant (space); union (`,`); `:nth(n)` (1-based, applies to each segment). There is no regex.
- States are attributes, not pseudo-classes: `[enabled="true"]`, `[focused="true"]`, `[checked="on"]` (`on`, `off`, `mixed`) and the like. `:state(x)` does not exist; xa11y rejects it.
- Other attributes are xa11y's: `role`, `name`, `value`, `description`, numeric ones (`row`, `column`, `index`, `depth`, `heading_level`, ...), `header`, `hidden_reason`, `landmark_type`, `live`, `url`, `web_role`. `text` is not a selector attribute (xa11y reads unknown names from raw platform data, so it matches nothing); text is only a returned field.
- Windows are ordinary elements with role `window`, so `window button` works.
- Invalid selectors fail with xa11y's message (`A11yError::Selector`).
- Selection is separate from shaping: a `fields` list chooses what each node returns.
- The exact grammar follows the pinned xa11y version; see its `selector.rs`.

## Read rules

- Depth, node count and bytes are clamped to hard caps. A cut result carries `truncated`, never silent.
- Ids are typed (window, node) and carry a snapshot generation; a stale id is rejected.
- Password values are redacted. Regexes are linear-time.
- Compact output by default (empty fields omitted); a `verbose` switch gives everything.
- Reads need no approval; anything that acts goes through the one enforcement path ([permissions](../../security/permissions.md)).

## Implemented (crate `hf-driver-a11y`, missions driver-a11y-read and thin-selector-layer)

- `A11yDriver` holds an xa11y `Provider` (`A11yDriver::system()` for the real one, `new(provider)` for tests with xa11y's mock). No own backend trait.
- Reads: `list_windows`, `window_infos`, `node_infos`, `list_window_nodes` (a tree through xa11y's capture, or flat matches with a selector), `list_nodes` (desktop-wide search), `list_window_nodes_matching`.
- Ids are `g<generation>:<handle>`; the driver keeps an id-to-element table per generation. `list_windows` and `list_nodes` start a new generation; older ids fail with a stale error. Listing the nodes of known windows stays in the generation.
- Window and node info are a snapshot taken when the id was issued; only the liveness check (does the element still exist) and the text read are live.
- Limits: defaults depth 8 and 500 nodes; hard caps depth 32, 5000 nodes, 256 KiB per response. `depth` counts levels below the window and applies to tree listing only (a selector search is not depth limited yet). A cut result has `truncated`; reduced requests have `clamped`.
- Password values read `[redacted]` and their text is dropped.
- Known limit: redaction is applied to output only, and xa11y matches selectors on the raw value, so a value selector such as `[value^="1"]` can probe a password field one bit at a time. Fix is v1 (hf-y0w.12) and must land before read tools are exposed through MCP.
- Search limits are not pushed down to xa11y yet: a search holds the full match list before the caps apply (v1, hf-y0w.11).
- Tests: the gate runs on xa11y's mock provider (no display). Real-desktop tests (`tests/desktop_read.rs`) are read only and `#[ignore]`d: `DISPLAY=:0 cargo test -p hf-driver-a11y --test desktop_read -- --ignored`. Apps that do not expose accessibility have no top-level windows there; that is a valid answer, not an error.
- Not wired to MCP yet (MCP Server epic). Observation ops (`wait_for`, `assert`) wait for the run engine.
