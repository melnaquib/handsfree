//! The driver. Its steps are not registered yet.

use std::fmt;
use std::sync::{Arc, OnceLock, RwLock, Weak};

use crate::clipboard::ClipboardPort;
use hf_driver::{CoordMiddleware, Driver, DriverRunContext, StepError, StepSet, StepTurn};
use xa11y::Provider;

const DESCRIPTION: &str = "Accessibility driver (xa11y)";

/// The accessibility driver. A step acts on the target it is given; the driver itself holds only
/// its [`CoordMiddleware`]. A clone is the same driver: they share their state.
#[derive(Debug, Default, Clone)]
pub struct A11yDriver {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    /// The accessibility provider; none means the platform's own, found on first use.
    provider: Option<Arc<dyn Provider>>,
    coord_middleware: RwLock<Option<Arc<CoordMiddleware>>>,
    clipboard: ClipboardPort,
}

impl A11yDriver {
    /// A driver whose clipboard steps use `clipboard` (tests give one with fakes).
    pub fn with_clipboard(clipboard: ClipboardPort) -> Self {
        A11yDriver {
            inner: Arc::new(Inner {
                clipboard,
                ..Inner::default()
            }),
        }
    }

    pub(crate) fn clipboard(&self) -> &ClipboardPort {
        &self.inner.clipboard
    }
}

impl fmt::Debug for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inner")
            .field("provider", &self.provider.as_ref().map(|_| "custom"))
            .finish_non_exhaustive()
    }
}

impl A11yDriver {
    /// A driver that searches the given provider's tree, such as xa11y's in-memory mock.
    pub fn with_provider(provider: Arc<dyn Provider>) -> Self {
        A11yDriver {
            inner: Arc::new(Inner {
                provider: Some(provider),
                ..Inner::default()
            }),
        }
    }

    /// The provider a step resolves its target in.
    pub(crate) fn provider(&self) -> Result<Arc<dyn Provider>, StepError> {
        match &self.inner.provider {
            Some(p) => Ok(Arc::clone(p)),
            None => xa11y::provider().map_err(StepError::failed),
        }
    }
}

impl Driver for A11yDriver {
    type Run = ();

    /// Sets this driver's [`CoordMiddleware`], which waits for this driver's `step_turn`. The
    /// server, which is not the driver, takes it from [`Driver::coord_middleware`] and registers
    /// it. The middleware holds the driver's state weakly: the driver holds the middleware.
    fn init(&self) {
        let inner: Weak<Inner> = Arc::downgrade(&self.inner);
        let turn: StepTurn = Arc::new(move |run_cxt| {
            let inner = inner.clone();
            Box::pin(async move {
                if let Some(inner) = inner.upgrade() {
                    A11yDriver { inner }.step_turn(run_cxt).await;
                }
            })
        });
        self.set_coord_middleware(Arc::new(CoordMiddleware::new(turn)));
    }

    fn coord_middleware(&self) -> Option<Arc<CoordMiddleware>> {
        self.inner.coord_middleware.read().ok()?.clone()
    }

    fn set_coord_middleware(&self, middleware: Arc<CoordMiddleware>) {
        if let Ok(mut slot) = self.inner.coord_middleware.write() {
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
