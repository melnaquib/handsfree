//! The driver. Its steps are not registered yet.

use std::sync::OnceLock;

use hf_driver::{Driver, DriverRunContext, StepSet};

const DESCRIPTION: &str = "Accessibility driver (xa11y)";

/// The accessibility driver. It holds nothing: a step acts on the target it is given.
#[derive(Debug, Default, Clone, Copy)]
pub struct A11yDriver;

impl Driver for A11yDriver {
    type Run = ();

    fn steps(&self) -> &StepSet<()> {
        static OPS: OnceLock<StepSet<()>> = OnceLock::new();
        OPS.get_or_init(|| StepSet::new(DESCRIPTION))
    }

    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }

    // The plan hooks (`sequence_approval`, `begin_plan`, `before_call`, `end_plan`) are the
    // trait's: they do nothing yet.
}
