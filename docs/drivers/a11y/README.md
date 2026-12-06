# Accessibility driver

Status: draft

The driver that reads and operates desktop apps through the platform accessibility tree. It is one driver: read and act are two sets of steps of the same `A11yDriver`, registered with the shared [`hf-driver`](../README.md) crate. It is a thin layer over xa11y (see [tech stack](../../tech-stack/README.md)).

## Scope

| Area | Epic | Version | Supports |
|---|---|---|---|
| Read | Driver a11y: read (hf-y0w) | v0 | window info, node info, tree |
| Observation steps | hf-y0w.6 | v0 | wait_for, read, assert, capture (on top of read) |
| Actions | Driver a11y: actions (hf-vfj) | v0 | focus, close window, invoke, click, set value, type text, launch and open; mouse, key and scroll (hf-vfj.4) wait for an input crate |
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

## Steps (crate `hf-driver-a11y`)

A step is an `async fn` that takes only what it needs and calls xa11y inside `spawn_blocking`. It can be called as it is, from Rust, with a [`Target`], and awaited. Nothing in a step decides whether it may run: policy, approval, audit and ids belong to the wrapper that runs steps inside a plan, which does not exist yet.

| Step | Kind | Takes |
|---|---|---|
| `window_info` | read | a window |
| `node_info` | read | a node |
| `tree` | read | a window or node; `depth`, `nodes` (defaults 8 and 500) |
| `focus` | act | a window (brought to the front) or a node |
| `close_window` | act | a window |
| `invoke` | act | a node; `name`, the accessibility action |
| `click` | act | a node; tries `press`, `click`, `toggle`, `activate` |
| `set_value` | act | a node; `value` |
| `type_text` | act | a node; `text` |
| `launch_program` | act | `program`, `args`; no shell |
| `open_target` | act | `target`, a file or URL for the default handler |
| `clipboard_copy` | act | `text` (at most 1 MiB); sets the clipboard text |
| `clipboard_paste` | act | `text` (at most 1 MiB); `chord`, default `ctrl+v` (`ctrl+shift+v` for terminals). Puts the text on the clipboard, sends the chord, waits, and writes the previous text back |

- **Target.** `Target` is an xa11y `Element`, or an [`Expr`](../README.md) that names one. An element is used directly. `Target` also parses from text, as an `Expr` with only a body; nothing resolves an `Expr` yet, so a step given one fails with `unsupported`. The scheme planned for ids is `xa11y_stable_id`: an element's `stable_id` (see xa11y), selected with `[stable_id="…"]`.
- **Registration.** None yet: the steps are not registered, so the driver's registry is empty. `A11yDriver` is a unit struct and `start_run()` gives an empty context.
- **Plan hooks.** `begin_plan` (async) asks the human once through `hf_driver::human::approve_plan` with the driver's `approval_timeout()` (see the [drivers README](../README.md)); no answer in time is No; it tells act steps from read steps by the driver's `StepSet`, which has no steps yet, so it asks nothing until they are registered. `sequence_approval`, `before_call` and `end_plan` are the `Driver` trait's, with empty bodies.
- **Talking to the human.** `user_confirm` (Yes/No, `confirmed`) and `user_notify` (message with OK, `acknowledged`) use `hf_driver::human`. Only an explicit Yes or OK is true; No, a closed box, a timeout (`timeout_ms`) and no installed dialogs are false. The steps await the dialog, so only the asking step waits. A timeout does not close the box on screen (rfd cannot), and rfd has no default button.
- **Clipboard.** The steps use the `arboard` crate (text only). The text is never logged or put in an error; only its length. `clipboard_paste` returns `dispatched` (the chord was sent; the app taking the text is not known) and `restored` (the previous text was written back). It restores only when the clipboard still holds the pasted text, and only text is restored: an empty or non-text clipboard stays with the pasted text and `restored` is false. The wait before the restore is 200 ms plus 2 microseconds per byte, at most 2 s. Clipboard steps run one at a time. A clipboard manager with history will record the pasted text. There is no step that reads the clipboard (privacy; a follow-up).
- **Clipboard limits.** X11, Wayland compositors with a data-control protocol (wlroots, KDE, Hyprland), macOS and Windows work through arboard. GNOME on Wayland has no data-control protocol: arboard cannot set the clipboard without a focused window of its own, the steps return a `Failed` error and there is no workaround (portals, `wl-copy`) by design. On Linux the text is only served while the driver process runs. The paste chord needs the key input of bead hf-vfj.4, which does not exist yet: until then `clipboard_paste` sets the clipboard, fails with "no paste was made" and restores it; the key sender is a trait (`KeySender`) with `NoKeys` as the default.
- **Passwords.** A password element's value reads `[redacted]` in `node_info` and `tree`.
- **Not here.** Listing windows and searching (`list_windows`, `search`) need ids and wait for the plan wrapper. The approval steps (`approve`, `handoff`, `checkpoint`), the policy, the approvers, audit, typed ids with generations and read caps were removed; the policy will be rebuilt around the plan wrapper.
- **Tests.** `crates/hf-driver-a11y/tests/steps.rs` runs on xa11y's mock provider (no display).
