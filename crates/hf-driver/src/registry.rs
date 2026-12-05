//! Drivers register themselves here, so the server finds them without naming their crates.

use crate::{Driver, DriverHooks};

/// What the server needs of a driver. [`Driver`] has an associated type, so it cannot be used as
/// a trait object; this is its object-safe part, implemented for every driver.
pub trait ErasedDriver: Send + Sync {
    /// See [`Driver::init`].
    fn init(&self);
    /// See [`Driver::coord_hooks`].
    fn coord_hooks(&self) -> Option<DriverHooks>;
    /// Adds the driver's tools to the server being built. pmcp's `McpServer::register` takes the
    /// driver by value, so this consumes it: take the hooks first.
    fn register(self: Box<Self>, builder: pmcp::ServerBuilder) -> pmcp::ServerBuilder;
}

impl<D: Driver + pmcp::McpServer + Send + Sync> ErasedDriver for D {
    fn init(&self) {
        Driver::init(self);
    }

    fn coord_hooks(&self) -> Option<DriverHooks> {
        Driver::coord_hooks(self)
    }

    fn register(self: Box<Self>, builder: pmcp::ServerBuilder) -> pmcp::ServerBuilder {
        pmcp::McpServer::register(*self, builder)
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
