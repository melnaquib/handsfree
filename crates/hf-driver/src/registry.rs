//! Drivers register themselves here, so the server finds them without naming their crates.

use std::sync::Arc;

use crate::{CoordMiddleware, Driver};

/// What the server needs of a driver. [`Driver`] has an associated type, so it cannot be used as
/// a trait object; this is its object-safe part, implemented for every driver.
pub trait ErasedDriver: Send + Sync {
    /// See [`Driver::init`].
    fn init(&self);
    /// See [`Driver::coord_middleware`].
    fn coord_middleware(&self) -> Option<Arc<CoordMiddleware>>;
}

impl<D: Driver + Send + Sync> ErasedDriver for D {
    fn init(&self) {
        Driver::init(self);
    }

    fn coord_middleware(&self) -> Option<Arc<CoordMiddleware>> {
        Driver::coord_middleware(self)
    }
}

/// One registered driver: its name and how to make it.
pub struct DriverEntry {
    pub name: &'static str,
    pub make: fn() -> Box<dyn ErasedDriver>,
}

/// The registered drivers, in no particular order. A driver crate adds one with
/// `#[hf_driver::linkme::distributed_slice(hf_driver::DRIVERS)]` on a `static DriverEntry`.
#[linkme::distributed_slice]
pub static DRIVERS: [DriverEntry];

/// The registered drivers.
pub fn drivers() -> impl Iterator<Item = &'static DriverEntry> {
    DRIVERS.iter()
}
