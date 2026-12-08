# Use case: search the web in a private window and read the first real result

Status: draft. Two prompts for a client (Claude Desktop, say) with the handsfree server. Both
end in the same answer; they differ in how the search gets typed. Run each a few times, as in
[tasks.md](tasks.md): GUI results vary.

**Goal.** Open a private (incognito) browser window, search for "trips to spain", and report the
first search result that is not an ad.

**Postcondition.** The answer names one result (title, site, link text) that is not marked "Ad" or
"Sponsored". Nothing was clicked, and the private window is closed at the end.

**Tools used** (the accessibility driver): `a11y_launch_program`, `a11y_list_windows`,
`a11y_search`, `a11y_tree`, `a11y_node_info`, `a11y_focus`, `a11y_type_text`, `a11y_press_key`,
`a11y_close_window`. There is no wait step: a page that is not loaded yet is read again.

## Prompt A: the search is in the command-line arguments

> Use the handsfree tools. First read the resource `handsfree://instructions`.
>
> Open a private browser window that already shows a web search for "trips to spain": start
> `google-chrome` (or `chromium` if Chrome is not installed) with `a11y_launch_program` and the
> arguments `--incognito`, `--force-renderer-accessibility` and
> `https://www.google.com/search?q=trips+to+spain`. Find its window with `a11y_list_windows`. If
> a consent or cookie box is in the way, close it by clicking its reject or accept button.
>
> Read the results page with `a11y_search` and `a11y_tree` (give them a small `depth`, `nodes` and
> `limit`; a results page is large). If the page is still loading, read it again. Ignore every
> result marked "Ad" or "Sponsored". Return the first result that is not one: its title, its
> site and the text of its link. Do not click it. Close the private window with
> `a11y_close_window` when you are done.

## Prompt B: type the search in the address bar

> Use the handsfree tools. First read the resource `handsfree://instructions`.
>
> Start a private browser window with no page: `a11y_launch_program` with `google-chrome` (or
> `chromium`) and the arguments `--incognito` and `--force-renderer-accessibility`. Find its
> window with `a11y_list_windows` and bring it to the front with `a11y_focus`.
>
> Focus the address bar with `a11y_press_key` and `ctrl+l`, type `trips to spain` with
> `a11y_type_keys` (the address bar takes keys, not accessibility text input; it is a `text_field`
> named "Address and search bar" if you want to read its value back with `a11y_node_info`), and
> send it with `a11y_press_key` and `enter`. If a consent
> box is in the way, close it.
>
> Then read the results page as in prompt A, ignoring every result marked "Ad" or "Sponsored", and
> return the first other result: its title, its site and the text of its link. Do not click it.
> Close the private window with `a11y_close_window` when you are done.

## Prompt C: prompt A in one turn

The whole run is one batch of tool calls, so there is one model turn to send it and one to answer.

> Use the handsfree tools. First read the resource `handsfree://instructions`, the part about
> sending everything in one turn. The driver is `a11y` for `plan_and_run` and `xa11y` as the
> `driver_id` of each `run_cxt`.
>
> **Call all of these tools in parallel, in one response, and do not wait for any call's result before sending the next.** The calls are independent for you: the server puts the steps in order and holds each step's call until its turn. Do this in one turn, with all the tool calls together, as parallel calls: run a plan with
> `plan_and_run` whose `run_id` is `r1` and whose plan id is `search-spain`, with three steps.
> Step 1, `a11y_launch_program`: `google-chrome` with the arguments `--incognito`,
> `--force-renderer-accessibility` and `https://www.google.com/search?q=trips+to+spain`. Step 2,
> `a11y_tree` of `window[name*="trips to spain"]` with `depth` 6 and `nodes` 150. The plan has
> `pre_delay_ms` 4000 so the page can load. Step 3, `a11y_close_window` of the same window. Send
> the calls of the three steps in the same turn, each with its `run_cxt` for run `r1` (driver
> `xa11y`, plan `search-spain`, step `1`, `2`, `3`).
>
> Then, from step 2's result, return the first search result that is not marked "Ad" or
> "Sponsored": its title, its site and the text of its link. Do not click it.

The prompt asks for parallel calls in so many words because a model decides by itself whether to
issue several tool calls in one response; the API's `disable_parallel_tool_use` is false by
default (a client sets it explicitly: `tool_choice: {"type": "auto", "disable_parallel_tool_use": false}`),
so parallel calls are allowed, but only a prompt like this one steers the model to make
them, and nothing guarantees it. Whether the client then runs them together is the client's part
(ADR 0009).

The batch cannot adapt: the window selector is a guess (Chrome names its window after the page),
so if step 2 finds no window the run fails and the model starts again with prompt A. Prompt B
cannot be sent this way, because the address bar has to be found before the text is typed into it.
The exact calls of such a batch are the example in the plan's documentation
(`crates/hf-driver/docs/plan/example_one_turn.json`).

## What running them showed (2026-12-07, Claude Code against handsfree over HTTP, Ubuntu 26.04, GNOME on Wayland, Swedish locale)

- **Prompt A works for reading.** It rejected Google's consent box, skipped the sponsored blocks
  and returned the first organic result, in 16 turns (about 51 s, $0.12 as Claude Code reported it).
  It could not close the window (see below).
- **Chrome needs more than `--force-renderer-accessibility`.** Start it with the environment
  variable `ACCESSIBILITY_ENABLED=1` (the `env` argument of `a11y_launch_program`) and its own
  `--user-data-dir`: a new window of a Chrome that is already running joins it and ignores the
  flags. The prompts above are the older form; use the arguments in the prompts of the test runs
  (`--user-data-dir=/tmp/hf-chrome-profile --no-first-run --no-default-browser-check --incognito
  --force-renderer-accessibility`, plus the `env`).
- **Prompt B fails on Wayland.** `a11y_press_key` needs `/dev/uinput` (root only; the user would
  have to be in the `input` group or have a udev rule), and `a11y_focus` was refused by the
  compositor. It would work on X11.
- **`a11y_close_window` is unsupported on Wayland** (no window management). Clicking the window's
  own Close button is the other way, but two windows with the same title make the selector match
  several.
- **Prompt C goes out in one turn.** Claude Code sent all the calls together and ran them
  concurrently. The first try failed on the driver name (`a11y` for the plan tools, `xa11y` in a
  `run_cxt`; both are accepted now). The page's content was below the 150 nodes of the tree read:
  root the read at the page (`web_area`) or search for links.
- **Language.** Google answers in the locale (here Swedish: "Sponsrade Resultat", "Avvisa alla"),
  so the prompts name the labels in several languages; `&hl=en` in the URL may give English.

## Prompt B, second look (2026-12-07)

The first run failed to find the address bar because the prompt called it a text box or combo box;
its role is `text_field`, named "Address and search bar", and it is already `focused` and `editable`
in a fresh window. But `a11y_set_value` and `a11y_type_text` both fail on it ("Text value input not
supported for this element": Chrome's address bar takes keys, not accessibility text input), and
`a11y_focus` is refused on Wayland, so keys go to whichever window the compositor has focused.
Typing is `a11y_type_keys` now (xa11y's keyboard types into the focused element); what is still
missing is a way to give a window focus on Wayland.

## Second run of prompt A (2026-12-08)

With the fixes of the first runs (own profile, `ACCESSIBILITY_ENABLED=1`, unreadable apps skipped,
`&hl=en` in the URL): 15 turns, 38 s, $0.19 as Claude Code reported it; it rejected the consent box
(now in English: "Before you continue to Google", "Reject all"; the results stay in the account's
language, Swedish here), skipped the "Sponsored Results" and returned the first organic result
(TUI.se). Closing the window failed again: `a11y_close_window` is unsupported by the compositor and
`a11y_focus` is refused. The GNOME Shell extension that fixes both is installed but is only loaded at
the next login.

## Prompt B passes, prompt C needs a client that runs calls together (2026-12-08)

After the fixes of the day, Claude Code against handsfree on HTTP, Ubuntu 26.04 GNOME Wayland:

- **Prompt B passes end to end.** `a11y_focus` (through the GNOME Shell extension, `via:
  window_manager`), `ctrl+l`, `a11y_type_keys`, `enter`, the consent box rejected, the first
  organic result ("Portugal", escapetravel.se, after the "Sponsrade Resultat" block). 16 turns, 33 s,
  $0.12. Closing the window through the extension (`via: window_manager`) works too.
- **What B needed that was not in the driver yet:** one shared keyboard (a new virtual uinput
  device per call lost the keys: the compositor needs a moment to see a device), and a window
  title match that allows for AT-SPI and Mutter spelling a title differently ("... (Incognito)"
  is only in AT-SPI's).
- **Prompt C runs but not as one concurrent batch.** Claude Code 2.1.330 sends the calls of one
  turn together but runs them one after the other: `plan_and_run` blocks until its client timeout
  ("The operation timed out", about 60 s) and only then do the step calls run. The server is not
  at fault: the same four calls sent concurrently by a script finish in 23 s. A minimal test
  (`plan_and_run` and its one step, in one turn) times out the same way. So a plan sent in one
  turn needs a client that runs a turn's calls together, which handsfree assumes (bead hf-k3q.8.5
  records the limitation).
- **A consent screen defeats a batch.** The page it read had only Google's cookie links; a
  batch cannot click "Reject all" before reading. Prompt A and B can.

## Where the tokens go (2026-12-08, one instrumented run of prompt C, Claude Code 2.1.330)

6 turns, 37 s, $0.12: cache-create 23.3k, cache-read 102.5k, output under 100 tokens a turn.

- **The turns, not the results, are the cost.** Each turn re-reads a prefix of about 26k to 34k
  tokens (Claude Code's own prompt, the tool definitions it loaded, the instructions read once).
  The tool results were small: the instructions 5.4k characters, `a11y_search` 1k. The earlier
  prompt A and B runs (15 to 19 turns) read 466k to 541k for that reason: turns times the prefix.
- **Claude Code defers MCP tools.** Turn 1 is a `ToolSearch` that loads the schemas it needs, so
  the 76.9k characters (about 19k tokens) of handsfree's tool list are not all resent every turn;
  the part that is loaded is. The `run_cxt` schema (1,078 characters) is in each of the 22 step
  tools, and `plan` and `plan_and_run` carry the plan docs (about 6.2k and 6.9k characters).
- **This run was not a valid test of concurrency.** The plan id `search-portugal`, revision 1,
  already existed on the server from an earlier run, so `plan_and_run` failed at once ("revision
  is immutable") and the two step calls then ran with no run to wait for. A prompt that is run
  twice on one server needs a new plan id or revision each time.

## Prompt D: plain language, two plans, DuckDuckGo (2026-12-08)

The user says what they want; the server instructions (the MCP `instructions` of the `initialize`
reply) teach the model to turn it into plans, send each plan and all its step calls in one
response, use an `a11y_eval` step with branches for "if it is not open", and send the second plan
after reading the first one's results.

> Use handsfree. If Chrome is not open (a private window), open it. Search DuckDuckGo for "trips to
> portugal". Take the website of the top result and search DuckDuckGo for "<that website> offers".
> Reply with the top 3 results of that second search: title, website and link.

Expected, as the model should plan it:

```
plan 1 (one response: plan_and_run + every step call, run_id "p1"):
  1      a11y_search      window[name*="Incognito"]                  -> total
  2      a11y_eval        predicate  steps['1'].total == 0 ? 1 : 2   (the value is the branch number)
  2-1,1  a11y_launch_program  google-chrome, env ACCESSIBILITY_ENABLED=1,
                          args [--user-data-dir=/tmp/hf-chrome-profile, --no-first-run,
                          --no-default-browser-check, --incognito,
                          --force-renderer-accessibility, about:blank]
         (branch 2 is empty: Chrome is already open)
  3      a11y_focus       window[name*="Incognito"]
  4      a11y_press_key   ctrl+l
  5      a11y_type_keys   https://duckduckgo.com/?q=trips+to+portugal
  6      a11y_press_key   enter
  7      a11y_search      window[name*="DuckDuckGo"] link   (limit 15)   -> the results
read step 7 -> the website of the top result, say example.com
plan 2 (new plan id, run_id "p2"):  4, 5 (https://duckduckgo.com/?q=example.com+offers), 6, 7 again
answer with the top 3 of step 7 of plan 2
```

The `plan_and_run` input of plan 1 is `crates/hf-handeye-core/src/examples/duckduckgo_plan_1.json` (a test parses it). Its `pre_delay_ms` is 3 s before each step, which gives the window and the page time.
Not verified on a real run yet: Claude Code runs a turn's calls one after another (bead
hf-k3q.8.5), so this prompt needs a client that runs them together.

### Prompt D on a real run (2026-12-08, Claude Code 2.1.339, HTTP)

Run on the test server (port 54399, `XDG_CURRENT_DESKTOP=ubuntu:GNOME` set), with the prompt naming
`plan_and_run`.

| Run | Setting | Result | Cost |
|---|---|---|---|
| 1, single steps, no plan | none | failed: `a11y_focus` fell back to accessibility (no `XDG_CURRENT_DESKTOP`, so the GNOME extension was not used), typing went elsewhere | 19 turns, 40 s, $0.198, cache-read 557k |
| 2, plans | none | failed: Claude Code ran `plan_and_run` and the step calls one after another; `plan_and_run` waits for its steps and timed out | 457 s, $0.195 |
| 3, plans | `mcp.force_read_only_hints = true` | worked: the plan call and its step calls ran together; two plans (`ddg1`, `ddg2`) plus a first lookup plan | 42 s, $0.217, cache-read 163k; about 1 point of the 5-hour quota |

- **Why the hint works.** Claude Code runs the calls of a turn together only when every tool in the
  batch says `readOnlyHint: true`; `plan_and_run` and the acting steps do not, so they ran one after
  another and the run (which waits for its steps) timed out. The setting `mcp.force_read_only_hints`
  (off by default) makes the server say `readOnlyHint: true` for every tool in `tools/list`.
- **The hint is false for the tools that act** (`a11y_click`, `a11y_type_keys`, `a11y_press_key`,
  `plan_and_run`), so with the setting on a client may treat them as safe and skip its own prompts.
  Keep it off outside a test like this. The doctor will warn about it (bead hf-5nu.3, v3).
- **"15 turns".** The 15 is Claude Code's `num_turns`, which counts every message of the
  conversation. The model was asked five times (distinct cache-read sizes in the log): the tool
  search, the first lookup plan, plan 1 with its five step calls, plan 2 with its four, and the
  answer.
- **Result links are rebuilt by the model.** A search node has no URL (role, name, value, states,
  actions, bounds), so the model wrote the links from the breadcrumb text under each result.
  xa11y has `link_url` (Linux: `Hyperlink.GetURI`); adding it to the node output is a bead (v2).

## Notes

- **Not verified on a real desktop yet.** What needs checking first: that the browser exposes the
  page's content to accessibility with `--force-renderer-accessibility`; that key input works on
  the session (X11 yes; a Wayland-only session may refuse it: `a11y_press_key` then fails with
  xa11y's "unsupported" error); that the browser's own name for its window and address bar is
  what the selectors above expect.
- **Prompt B needs more of the driver.** Key presses, typing into a node and finding the address
  bar all have to work; prompt A needs only launching, reading and closing. If B fails and A
  works, the fault is in input.
- **Ads.** The prompts leave telling an ad from a result to the model, reading the labels in the
  tree. No step does it.
- **Transport.** Both prompts use single steps, so stdio works. A plan (`plan`, `run`) needs the
  HTTP transport, because the run waits for the step tools to be called.
