# Quickstart

```rust
let driver = ActingDriver::new(provider, policy, approver, audit, run_id).with_launcher(launcher); // provider: Arc<dyn xa11y::Provider>; tests use xa11y::mock; real desktop: ActingDriver::system(...)
let result = driver.execute(Action::Click { node, expect_window: None })?;
assert!(result.dispatched);
```
Run: `cargo test -p hf-driver-a11y`; real desktop (test machine only): `DISPLAY=:0 cargo test -p hf-driver-a11y -- --ignored`.
