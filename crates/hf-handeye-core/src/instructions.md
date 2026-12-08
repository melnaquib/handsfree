# handsfree: how to use this server

handsfree lets you look at and act on the user's desktop through its accessibility tree. The tools
are named after their driver: `a11y_*` are the accessibility driver's steps. Steps that only look
(`read`) change nothing; steps that act (`act`) can change the desktop, so use them with care and
ask the user when the step is risky.

## Single steps

For now a step's tool is rejected when it is called with no `run_cxt` (the setting `run.reject_steps_without_run_cxt`, on by default): steps go only as part of a plan, sent as described under Plans below. A target (a window or a node) is an xa11y selector
string that must match exactly one element. Look first: `a11y_list_windows` lists the windows,
`a11y_search` finds the nodes a selector matches (any number, with a `limit`), `a11y_tree` shows a
subtree (give it `depth` and `nodes` to keep the answer small), `a11y_node_info` and
`a11y_window_info` describe one. Act second (`a11y_focus` and `a11y_close_window`, which on GNOME use the handsfree Shell extension first because accessibility cannot move the focus on Wayland (their answer says `via`: `window_manager` or `accessibility`); `a11y_click`, `a11y_type_text`, `a11y_press_key` for
keys such as `enter` or `ctrl+l`, `a11y_launch_program` with its arguments), and look again to check
what happened. Roles in selectors are snake_case (`window`, `toolbar`, `button`, `link`, `heading`, `text_field` for an edit box, `web_area`); a role that does not exist (say `text_box`) matches nothing: a search says so in its `hint`, and a target says so in its error. `a11y_set_value` and `a11y_type_text` need a node that accepts text through accessibility: Chrome's address bar, `text_field[name="Address and search bar"]`, does not ("Text value input not supported for this element"), so there only real key presses reach it: `a11y_press_key` for keys and chords, `a11y_type_keys` for text typed into whatever has the focus. They go to the window that has the keyboard focus, which `a11y_focus` may be unable to change on Wayland, so check the focus first. There is no tool that waits: if a page or window is not ready, look again. A web
page's content is in the tree only if the browser exposes it (Chrome with
`--force-renderer-accessibility`).

## `run_cxt` and `args_overrides`

Every step tool takes an optional `run_cxt`: `{driver_id, plan_id, run_id, step_id}`, which says
where in a plan the call belongs (a call without it is a plain call). Besides those four it may
carry `args_overrides`: a map from an argument's name to an `Expr` `{scheme, kind, body}`, which
replaces that argument with a value computed when the step runs, for example the element found by
an earlier step.

* `scheme` says who reads `body`: `xa11y_stable_id` and `xa11y_selector` look an element up, `cel`
  computes a value (over `steps['id']`, the results of the steps done so far).
* `kind` is a free string saying what comes out: `element`, `window`, `string`, `bool`, `json`.

Status: the middleware that evaluates overrides (`CoordMiddleware`, `eval_overrides`) is not built
yet, so an override is accepted and ignored: the step runs with the arguments as you sent them.

## Plans and runs

A plan is a JSON document: a tree of steps, each with its `id` (its position, see below) and the tool it calls (`method`, required: every step is a tool call) and its
`args` (for reference: the real arguments are in the step's own call), with optional `pre_conds` and `post_conds` (CEL, kind `bool`), `warn_on_fail` and
a timeout. The waits before and after a step are the plan's (`pre_delay_ms` and `post_delay_ms` on the plan, for all its steps), never a step's. Step ids are assigned by position: `1`, `2`, `2,1`.

1. `plan_and_run` sends the plan and starts its run in one call (`plan` with its `driver`, and `run` with your `run_id`). A plan is one-shot: sending the same plan id again makes a new revision, never an error and never the old plan. The accessibility driver is `a11y` as the `driver` and `xa11y` as the `driver_id` of a `run_cxt`; either name works as `driver`. (The `plan` and `run` tools are switched off for now.)
3. The run does not call the step tools. It releases one step at a time, in order, and waits.
   You call that step's tool with `run_cxt` set to
   `{"driver_id": "xa11y", "plan_id": ..., "run_id": ..., "step_id": ...}`. The call waits until
   the run releases the step, then runs and reports its result to the run.
4. The `run` call stays open until the run is over and reports one progress notification for each
   step that finishes. Call the step tools on another request, so use a transport that handles
   requests concurrently (HTTP).
5. `a11y_run_end` (with `run_cxt`) ends a run early.

A step with `branches` (a list of lists of steps) picks one list, and its own result is what picks it: it must be a whole number, the branch itself (from 1; a bool, a string or 0 fails the run; a number with no such branch warns and no branch goes). Any step can have branches; the step for a question is `a11y_eval` (a `predicate` in CEL over the earlier results, `steps['1']`, whose `value` is the result). Only the chosen branch's steps are released, and their ids carry the branch: `2-1,1` is the first step of branch 1 of step 2. Use that id as `step_id` in `run_cxt`.

### Everything in one turn

You do not call the steps one turn at a time. Turn what the user asks into a plan and **call all of these tools in parallel, in one response**: the `plan_and_run` call and the call of every step's tool, as several tool calls in the same message, without waiting for any call's result before sending the next. They are independent as far as you are concerned: the server orders them and holds each step call until its turn, whatever order they arrive in. Choose a `run_id` yourself (the `run_id` of `plan_and_run`'s `run`), so every step call carries its `run_cxt` from the start: `plan_id` is the plan's `id`, `step_id` is `1`, `2`, ... (`2-1,1` inside a branch: see below).

* **A condition ("if Chrome is not open, open it") is a step with `branches`**: put the question in an earlier step (for example `a11y_search` for the window), then an `a11y_eval` step with the branches whose `predicate` reads it (`steps['1'].total == 0 ? 1 : 2`: 1 is branch 1, the first list, 2 is branch 2, the second). **Send the calls of the steps of both branches.** The server runs the branch that is taken and rejects the calls of the other with the reason ("branch 1 was taken"); a rejected call is not an error in your plan, ignore it.
* **A plan holds what you know when you send it.** The arguments of a step are fixed in its call. When a step needs something an earlier step will find (the website of the top search result, a window's title), send the first plan, read its results, then send the next plan in the same way.
* **Do not look first with a plan of its own** (listing windows, searching for the browser) and then plan again: put the question in the plan as a step and branch on it, as in the example below. A second plan is for what the first one's results tell you.
* A step that was skipped (its pre-condition is false) or a run that is over rejects the calls still waiting, the same way.
* `plan_and_run` waits for the calls of its steps, so send them in the same response, invoking all of them simultaneously rather than one after another.

A false pre-condition skips the step. A step whose tool fails, or a false post-condition (unless
the step is `warn_on_fail`), fails the run. A condition reads the results of the steps done so far
as `steps['1']`; a step that is not done is not in `steps`, so test with `'2' in steps`.

A tool called with a `run_cxt` that names no step the run is about to release waits for ever, and
so does the run. Take `plan_id`, `run_id` and `step_id` exactly from the run.
