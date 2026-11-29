# Accessibility driver

Status: draft

The driver that reads and operates desktop apps through the platform accessibility tree. It is one driver: read and act are two sets of ops of the same `A11yDriver`, registered with the shared [`hf-driver`](../README.md) crate. It is a thin layer over xa11y (see [tech stack](../../tech-stack/README.md)).

## Scope

| Area | Epic | Version | Supports |
|---|---|---|---|
| Read | Driver a11y: read (hf-y0w) | v0 | window info by id, node info by id, list windows nodes, list ui element nodes, limits and depth, typed ids |
| Observation ops | hf-y0w.6 | v0 | wait_for, read, assert, capture (on top of read) |
| Actions | Driver a11y: actions (hf-vfj) | v0 | focus, invoke, set value, click, typing, launch and open, approval ops (approve, handoff, checkpoint); mouse, key and scroll (hf-vfj.4) wait for an input crate |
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

- `A11yDriver` is a cheap, cloneable handle holding an xa11y `Provider` (`A11yDriver::system()` for the real one, `new(provider)` for tests with xa11y's mock). No own backend trait. `start_run()` (the `hf_driver::Driver` trait) gives a run context that shares the driver's provider and id table.
- Reads: `list_windows`, `window_infos`, `node_infos`, `list_window_nodes` (a tree through xa11y's capture, or flat matches with a selector), `list_nodes` (desktop-wide search), `list_window_nodes_matching`.
- Ids are `g<generation>:<handle>`; the driver keeps an id-to-element table per generation. `list_windows` and `list_nodes` start a new generation; older ids fail with a stale error. Listing the nodes of known windows stays in the generation.
- Window and node info are a snapshot taken when the id was issued; only the liveness check (does the element still exist) and the text read are live.
- Limits: defaults depth 8 and 500 nodes; hard caps depth 32, 5000 nodes, 256 KiB per response. `depth` counts levels below the window and applies to tree listing only (a selector search is not depth limited yet). A cut result has `truncated`; reduced requests have `clamped`.
- Password values read `[redacted]` and their text is dropped.
- Known limit: redaction is applied to output only, and xa11y matches selectors on the raw value, so a value selector such as `[value^="1"]` can probe a password field one bit at a time. Fix is v1 (hf-y0w.12) and must land before read tools are exposed through MCP.
- Search limits are not pushed down to xa11y yet: a search holds the full match list before the caps apply (v1, hf-y0w.11).
- Tests: the gate runs on xa11y's mock provider (no display). Real-desktop tests (`tests/desktop_read.rs`) are read only and `#[ignore]`d: `DISPLAY=:0 cargo test -p hf-driver-a11y --test desktop_read -- --ignored`. Apps that do not expose accessibility have no top-level windows there; that is a valid answer, not an error.
- Not wired to MCP yet (MCP Server epic). Observation ops (`wait_for`, `assert`) wait for the run engine.

## Ops and caps

The ops are plain functions registered by name into two maps with `op_read!` and `op_act!` (see [hf-driver](../README.md)). `driver_caps` lists them, with the declared discovery calls.

| Map | Ops | Target |
|---|---|---|
| read | `window_info`, `node_info`, `tree` | a window or node id |
| act | `focus`, `invoke`, `click`, `set_value`, `type_text` | a node id (`focus` also a window id; `type_text` none = the focused field) |
| act | `launch`, `open` | none |
| act | `approve`, `handoff`, `checkpoint` | none |

`list_windows` and `search` are discovery, not ops: they find things and issue the ids the ops work on. A read op can only look. Every act op ends in `A11yDriver::execute`, the one enforcement path.

## Actions (crate `hf-driver-a11y`, mission driver-a11y-actions)

One entry point acts: `A11yDriver::execute(Action)`. Build the driver with `A11yDriver::acting(provider, policy, approver, audit, run_id)` (or `system_acting` for the real desktop). A driver made with `new(provider)` can look and cannot act: its policy asks and nobody answers. The provider is private to the crate and only the enforcement path calls a mutating method. Actions are xa11y element actions on the element behind a typed id. Every call goes through the same steps:

1. **Validate.** Ids must be from the current snapshot generation (stale ids are refused). A request may name the window it expects (`expect_window`); a node that is not below that window is refused as foreign. Typed text is capped at 4096 characters. Program and target names must be non-empty, free of NUL and must not start with `-`.
2. **Policy.** A rule per action kind: allow, ask or deny. The default for every kind is **ask**. Only the host builds a policy; the model cannot.
3. **Approval.** `ask` calls the `Approver` (in the app, the approval dialog; `NoApprover` denies for headless runs). The wait is at most 120 seconds, then the request counts as denied. Password fields and the ops `approve`, `handoff` and `checkpoint` always ask, whatever the policy says: only the approver's grant succeeds, and nothing in a request or message can grant. A launch request shows the program and its arguments.
4. **Act, then verify.** The result separates `dispatched` from `verified` (`true`, `false`, `unverifiable`, `not_applicable`). Set value and typing read the value back; password fields, and fields that report no value, are `unverifiable` and never echoed. Focus is read back from the element's `focused` state, which AT-SPI reports on GNOME Wayland too: if focus did not move to the element, the result is `verified: false` with a reason (the toolkit or compositor may refuse focus changes), never a claim that it worked. Read-back re-reads the element through its parent and matches it by platform identity, because xa11y element data is a snapshot and handles change on every fetch.
5. **Audit.** One record per action, also for refusals: kind, target id or program name, outcome, approval answer, run id and the length of typed text. Never typed text, values or arguments.

Rules that follow from this:

- Nothing is sent when focus cannot be verified (typing into the focused field), when an id is stale or foreign, or when approval is missing.
- Click prefers the accessibility action (`press`, `click`, `toggle`, `activate`). With none, it is refused: pointer input does not exist yet.
- xa11y re-checks that an element is still the one captured before every action, so a node that closed after the read fails as stale or unknown and nothing is sent. The focused field (typing without a target node) is found with the selector `[focused="true"][editable="true"]` under the focused app; none found means nothing is sent.
- **No shell.** Programs start with `Command::new(program).args(args)`; arguments are literal (`launch.rs`, two functions). Files and URLs go to the default handler through `opener`.
- The approval dialog lives in the `handsfree` crate (`RequesterApprover`); the driver crate does not depend on it.
- Tests use xa11y's mock provider with a small write-through overlay (the mock only records actions). Launch tests run real programs (`true`, `touch`). Real-desktop tests (`xa11y_actions`, `open`) are `#[ignore]`d and run with `DISPLAY=:0`.

Not yet: mouse, key and scroll (hf-vfj.4), MCP tools for actions (MCP Server epic), the run engine wiring.

## Sequences and approval

`run_sequence` (see [hf-driver](../README.md)) runs ops one after another; every act op still goes through `A11yDriver::execute`, so policy, approval and audit apply to each step.

- `Policy::with_sequence_approval(mode)` sets the mode; the default is `at_start`. A call may ask for a stricter mode, never a looser one.
- `at_start`: the human approves the whole plan once (every step with its target and arguments; typed text and values by length only). Ops whose rule is "ask" then run without asking again, until the sequence ends.
- `none`: no plan approval; ops whose rule is "ask" count as granted, and their audit records carry no approval (nobody was asked). Use only where the host has decided to run unattended.
- `per_step_act`: every act step asks as it would on its own; read steps ask nothing.
- `per_step`: every step asks as it would on its own.
- A `launch` or `open` step whose program, arguments or target come from an earlier result (`$op[N]`) is not covered by the plan approval (the human saw only a placeholder): it asks for itself, showing the real values.
- A plan too long to show (4096 characters) is refused before anyone is asked; an empty plan asks nothing. Typed text and values are hidden in the plan by their key names `text` and `value` (any other key is shown as written).
- The plan grant is cleared when the sequence ends, also if a step panics, and a `per_step` or `per_step_act` sequence clears any earlier grant.
- In every mode: a `Deny` rule still denies, password fields and the approval ops (`approve`, `handoff`, `checkpoint`) still ask, and stale or unknown ids are refused.
- Each run (`start_run`) has its own run id (`<id>#<n>`) and its own plan grant. The provider and the id table are shared between runs, so a new listing makes the ids of every run stale.
- An approval waits for the human at most `Policy::approval_timeout()` (default 120 seconds, `APPROVAL_TIMEOUT`), then counts as denied. The host sets it from its settings with `Policy::with_approval_timeout`.
- `launch` and `open` are ordinary ops. With the default policy they ask; the request shows the program and each argument quoted and whole, and one too long to show (4096 characters) is refused. Allowing them in the policy runs whatever the program or its handler runs, with no shell and no PATH restriction.

## Closing a window

The act op `close_window` takes a window id and goes through the same path as every action (policy, approval naming the window, audit). It tries two methods:

1. The window's own Close button: the first button named exactly `Close` in the window's subtree (tree order, so window chrome before content) is pressed through its accessibility action. This worked on GNOME Wayland for a text editor; Chrome exposes such a button too.
2. If the window has no Close button, xa11y `Element::close()`. It works for X11 and Xwayland windows. On a native Wayland window it reports `Unsupported`, and the op fails with "this window has no Close button and the platform cannot close it with accessibility alone"; nothing else is tried.

The result is always `dispatched` with `verified: unverifiable`: the app may ask to save, so the window can stay open. List the windows again to see. The button name is matched in English only. Window-manager protocols, key chords and killing a process are separate tickets.
