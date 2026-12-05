# Quickstart: Expr evaluator and args_overrides middleware

## A call

```json
{"target": "button", "run_cxt": {"driver_id": "xa11y", "plan_id": "p", "run_id": "r", "step_id": "s",
  "args_overrides": {"target": {"scheme": "xa11y_stable_id", "kind": "element", "body": "ok-1"}}}}
```

`run_cxt.driver_id` must equal `Driver::id()` (`xa11y`). The middleware reports progress, waits for `step_turn` (5 s for now), calls the driver's `eval_overrides`, and the step receives `target` equal to `[stable_id="ok-1"]`. A call without `run_cxt` or with another driver id is not touched.

## Test it

- `cargo test -p hf-driver` for the middleware (built).
- `cargo test -p hf-driver-a11y` for `eval_overrides`, the xa11y schemes and calls through a real server (`tests/coord_hooks.rs` is the pattern).
