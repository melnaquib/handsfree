# 0009. The model sends the whole plan at once; the server coordinates, and does not bend to a client

* Status: accepted
* Date: 2026-12-08
* Deciders: Mustafa

## Context and Problem Statement

A plan is a list of steps, and each step is an MCP tool the model calls with a `run_cxt`. How do the
orchestration call (`plan_and_run`, `run`) and the step calls fit together?

On 2026-12-08, running the web search use case through Claude Code 2.1.330, the one-turn batch
(`plan_and_run` and every step's call together) timed out: Claude Code ran the calls of a turn one
after another, so `plan_and_run`, which stays open until the run ends, blocked the step calls
behind it until the client's time-out (about 60 s). The same calls sent concurrently by a script
finished in 23 s. The server was right and the client was not.

## Decision Outcome

**The model sends all the tool calls at once, the orchestration call included. The server
coordinates them.** Each step call waits at the middleware (`step_turn`) until the run releases its
step, whatever order the calls arrive in; a step call that arrives before its run waits for the
run; `plan_and_run` and `run` stay open until the run is over and report progress for every step
that finishes. The model chooses the run id, so every step call can carry its `run_cxt` from the
start.

**A client that does not run a turn's tool calls together is the client's limitation.** handsfree
documents it (the instructions say the client must run the calls together; the use case records
what each client did) and is not changed to suit it.

## What the client must do

handsfree needs a client that (1) lets the model call several tools in one response, (2) runs the
calls of that response at the same time, and (3) keeps each call open for as long as the run takes.

* **Parallel tool use stays on.** A client built on the Anthropic Messages API sets it explicitly,
  not by leaving it out: `tool_choice: {"type": "auto", "disable_parallel_tool_use": false}`. It is
  the default, and being explicit means nobody turns it off by accident.
* **The prompt steers the model**, and nothing guarantees it: the server instructions and the use
  case prompts say "call all of these tools in parallel, in one response".
* **Concurrent execution and the time-out are the client's.** Claude Code 2.1.330 ran a turn's MCP
  calls one after another, so `plan_and_run` timed out (hf-k3q.8.5).

## Rejected, and why these are wrong

Each of these changes handsfree to fit one client, which is the wrong direction: the server's
design is the product, a client's quirk is not. Do not propose them again.

1. **`run` / `plan_and_run` return at once** (a `wait=false` option, or the run going on in the
   background). It turns one coordinated call into a sequence the model must order, and moves the
   end of the run into something the model has to poll.
2. **The client calls the step tools in step order after `plan_and_run` returns.** The server
   keeps the order already; asking the model to do it too is the problem it solved.
3. **A `run_status` tool, or polling, to read a run's end.** Needed only because of 1.
4. **Any change to the plan, the run or the step tools whose only reason is that one client
   ordered or timed out its calls.**

What a client's limitation may change: the docs, the instructions text, a test client, a bead that
records the limitation (hf-k3q.8.5), and the choice of client.

## Consequences

* Pros: one coordinated call; the order is the server's, not the model's; the same plan works for
  a client that runs calls together.
* Cons: a client that runs calls one after another cannot send a plan in one turn. It can still
  call every step tool directly, as the use case prompts A and B do.

## Confirmation

The test `a_step_call_sent_before_its_run_in_the_same_turn_still_goes_in_its_turn` (real HTTP) and
the script run of the web search batch (23 s) show the server side. Re-run the use case with each
new client and record the result in `docs/usecases/web-search-trips-to-spain.md`.
