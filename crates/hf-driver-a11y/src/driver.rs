//! The driver. Its steps are not registered yet.

use std::sync::{Arc, OnceLock, RwLock};

use hf_driver::{CoordMiddleware, Driver, DriverRunContext, StepSet};

const DESCRIPTION: &str = "Accessibility driver (xa11y)";

/// The accessibility driver. A step acts on the target it is given; the driver itself holds only
/// its [`CoordMiddleware`].
#[derive(Debug, Default)]
pub struct A11yDriver {
    coord_middleware: RwLock<Option<Arc<CoordMiddleware>>>,
}

impl Driver for A11yDriver {
    type Run = ();

    /// Sets this driver's [`CoordMiddleware`]. The server, which is not the driver, takes it from
    /// [`Driver::coord_middleware`] and registers it.
    fn init(&self) {
        self.set_coord_middleware(Arc::new(CoordMiddleware::new()));
    }

    fn coord_middleware(&self) -> Option<Arc<CoordMiddleware>> {
        self.coord_middleware.read().ok()?.clone()
    }

    fn set_coord_middleware(&self, middleware: Arc<CoordMiddleware>) {
        if let Ok(mut slot) = self.coord_middleware.write() {
            *slot = Some(middleware);
        }
    }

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

fn make_a11y() -> Box<dyn hf_driver::ErasedDriver> {
    Box::new(A11yDriver::default())
}

#[hf_driver::linkme::distributed_slice(hf_driver::DRIVERS)]
#[linkme(crate = hf_driver::linkme)]
static A11Y: hf_driver::DriverEntry = hf_driver::DriverEntry {
    name: "a11y",
    make: make_a11y,
};
