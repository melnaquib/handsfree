# handsfree: how to use this server

handsfree reads and acts on the user's desktop through its accessibility tree. Its tools are `a11y_*` steps: read steps only look, act steps change the desktop (be careful). A step's tool is rejected without a `run_cxt`: **steps run only as part of a plan.**

## Send a plan: one response, all calls together

In ONE response call `plan_and_run` and the tool of every step of the plan, in parallel, without waiting for any result. The server orders them and holds each call until its turn.

- `plan_and_run` takes `plan` `{driver: "a11y", plan: {id, rev: 1, pre_delay_ms, post_delay_ms, steps}}` and `run` `{run_id}` (you choose it). The delays are the plan's, for all its steps, never a step's. A plan id is one-shot.
- A step is `{id, method, args, branches?, pre_conds?, post_conds?}`. `method` is its tool: every step is a tool call. `id` is its position: `1`, `2`, `3`; inside a branch `2-1,1` is the first step of branch 1 of step 2. `args` are for reference; the real arguments are in the step's own call.
- Each step call also carries `run_cxt`: `{"driver_id": "xa11y", "plan_id": ..., "run_id": ..., "step_id": ...}`.
- A plan holds only what you know now. When a step needs a result (the website of the top hit), send a second plan after reading the first one's results.
- Do not look first with a plan of its own: put the look in the plan as a step and branch on it.

## Branches replace if/then/else

A step with `branches` (a list of lists of steps) runs its own tool, and its result, a whole number from 1, picks the list. The step for a question is `a11y_eval`: `args.predicate` is `{"scheme":"cel","kind":"json","body":"..."}`, CEL over the results so far, `steps['1']`. A bool, text or 0 fails the run. Send the calls of the steps of every branch: the taken branch runs and the others are rejected ("branch 1 was taken"), which is no error.

Example: step 1 `a11y_search` for the Chrome window, then:

```json
{"id":"2","method":"a11y_eval","args":{"predicate":{"scheme":"cel","kind":"json",
 "body":"steps['1'].total == 0 ? 1 : (steps['1'].total == 1 ? 2 : 3)"}},
 "branches":[[{"id":"2-1,1","method":"a11y_launch_program"}],
  [{"id":"2-2,1","method":"a11y_focus"}],
  [{"id":"2-3,1","method":"a11y_user_notify"}]]}
```

None open: launch it. One: focus it. Several: tell the user.

## The steps

- Look: `a11y_list_windows`, `a11y_search` (`selector`, `limit`), `a11y_tree` (`root`, `depth`, `nodes`), `a11y_node_info`, `a11y_window_info`.
- Act: `a11y_focus`, `a11y_close_window`, `a11y_click`, `a11y_press_key` (`enter`, `ctrl+l`), `a11y_type_keys` (types into what has the focus), `a11y_type_text`, `a11y_launch_program`. `a11y_run_end` ends a run early.
- A target is an xa11y selector that matches exactly one element. Roles are snake_case: `window`, `link`, `text_field`, `web_area`; a wrong role matches nothing (see `hint`).
- Chrome's address bar takes only real keys: `ctrl+l`, `a11y_type_keys`, `enter`. A page is in the tree only with `--force-renderer-accessibility`. Nothing waits: if a page is not ready, look again.
- `pre_conds` and `post_conds` are CEL `bool`s: a false pre-condition skips the step; a failed tool or a false post-condition fails the run.
