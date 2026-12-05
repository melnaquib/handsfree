# Quickstart: Expr evaluator and args_overrides middleware

## Use it

```rust
let mut registry = ExprRegistry::default();
registry.register("xa11y_stable_id", Arc::new(Xa11yStableIdEval))?;
let middleware = ArgsOverridesMiddleware::new(registry, arg_names.clone());
builder = builder.tool_middleware(Arc::new(middleware)); // priority 60, after CoordMiddleware
```

A call:

```json
{"target": "button", "run_cxt": {"driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s",
  "args_overrides": {"target": {"scheme": "xa11y_stable_id", "kind": "element", "body": "ok-1"}}}}
```

The step receives `target` equal to `[stable_id="ok-1"]`.

## Test it

- `cargo test -p hf-driver` for the registry and middleware with fake evaluators.
- `cargo test -p hf-driver-a11y` for the xa11y evaluators and the call through a real server.
