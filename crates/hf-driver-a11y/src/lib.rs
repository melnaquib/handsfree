//! Accessibility driver: plain steps over xa11y. A step is a function that does its job on the
//! [`Target`] it is given, calling xa11y directly; it can be called as it is. Registration in
//! `hf_driver` is by the `name::op` the step tags generate. Nothing here decides whether a step
//! may run: that belongs to whatever calls it inside a plan.

mod driver;
mod info;
mod steps;
mod target;

pub use driver::A11yDriver;
pub use info::{Bounds, NodeInfo, WindowInfo, REDACTED};
pub use steps::*;
pub use target::Target;
