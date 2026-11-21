# Quickstart

```rust
let driver = ActingDriver::new(A11yDriver::new(FakeBackend::new()), launcher, policy, approver, audit, run_id);
let result = driver.execute(Action::Click { node, expect_window: None })?;
assert!(result.dispatched);
```
Run: `cargo test -p hf-driver-a11y`; real desktop (test machine only): `cargo test -p hf-driver-a11y --features xa11y -- --ignored`.
