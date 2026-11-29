# Quickstart

```rust
let driver = A11yDriver::acting(provider, policy, approver, audit, run_id); // provider: Arc<dyn xa11y::Provider>; tests use xa11y::mock; real desktop: A11yDriver::system_acting(...)
let result = driver.execute(Action::Click { node, expect_window: None })?;
assert!(result.dispatched);
// or as a plan runner does: find the step by name and call it with a target id and JSON arguments
let (_kind, step) = driver.steps().find("click").unwrap();
let out = step(&driver.start_run(), Some("g1:n7"), serde_json::Value::Null)?;
println!("{}", serde_json::to_string(&driver.driver_caps())?); // steps and discovery supported
```
Run: `cargo test -p hf-driver-a11y`; real desktop (test machine only): `DISPLAY=:0 cargo test -p hf-driver-a11y -- --ignored`.
