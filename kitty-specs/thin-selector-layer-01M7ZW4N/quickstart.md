# Quickstart: Thin selector layer over xa11y

```rust
use hf_driver_a11y::{A11yDriver, Fields, Limits};

let driver = A11yDriver::system()?;                       // real xa11y provider
let hits = driver.list_nodes(r#"button[name="OK"]"#, &Limits::default(), &Fields::compact())?;
```
Tests: `A11yDriver::new(xa11y::mock::build_provider())` (dev-dependency feature `test-support`).
Real-desktop (read only, by hand): `DISPLAY=:0 cargo test -p hf-driver-a11y -- --ignored`.
Gate: `make quality-gate`.
