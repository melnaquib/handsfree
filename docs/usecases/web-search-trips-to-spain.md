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
> Focus the address bar with `a11y_press_key` and `ctrl+l`, type `trips to spain` into the
> address bar with `a11y_type_text` (find the address bar node with `a11y_search`, a text box or
> combo box whose name has "Address"), and send it with `a11y_press_key` and `enter`. If a consent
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
> Do this in one turn, with all the tool calls together, as parallel calls: run a plan with
> `plan_and_run` whose `run_id` is `r1` and whose plan id is `search-spain`, with three steps.
> Step 1, `a11y_launch_program`: `google-chrome` with the arguments `--incognito`,
> `--force-renderer-accessibility` and `https://www.google.com/search?q=trips+to+spain`. Step 2,
> `a11y_tree` of `window[name*="trips to spain"]` with `depth` 6 and `nodes` 150, with
> `pre_delay_ms` 4000 so the page can load. Step 3, `a11y_close_window` of the same window. Send
> the calls of the three steps in the same turn, each with its `run_cxt` for run `r1` (driver
> `xa11y`, plan `search-spain`, step `1`, `2`, `3`).
>
> Then, from step 2's result, return the first search result that is not marked "Ad" or
> "Sponsored": its title, its site and the text of its link. Do not click it.

The batch cannot adapt: the window selector is a guess (Chrome names its window after the page),
so if step 2 finds no window the run fails and the model starts again with prompt A. Prompt B
cannot be sent this way, because the address bar has to be found before the text is typed into it.
The exact calls of such a batch are the example in the plan's documentation
(`crates/hf-driver/docs/plan/example_one_turn.json`).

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
