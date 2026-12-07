//! Drivers register themselves here, so the server finds them without naming their crates.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::{Driver, DriverHooks, DriverPlanError, Plan, Run};

/// What the server needs of a driver. [`Driver`] has an associated type, so it cannot be used as
/// a trait object; this is its object-safe part, implemented for every driver.
pub trait ErasedDriver: Send + Sync {
    /// See [`Driver::init`].
    fn init(&self);
    /// See [`Driver::coord_hooks`].
    fn coord_hooks(&self) -> Option<DriverHooks>;
    /// Another handle to the same driver (clones share state), for the plan tools to hold.
    fn share(&self) -> Arc<dyn ErasedDriver>;
    /// See [`Driver::id`]: the id a request names in `run_cxt.driver_id`.
    fn driver_id(&self) -> String;
    /// See [`Driver::get_plan`].
    fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>>;
    /// See [`Driver::get_plan_rev`].
    fn get_plan_rev(&self, plan_id: &str, rev: u64) -> Option<Arc<dyn Plan>>;
    /// See [`Driver::get_run`].
    fn get_run(&self, run_id: &str) -> Option<Arc<Run>>;
    /// See [`Driver::add_plan`].
    ///
    /// # Errors
    /// As [`Driver::add_plan`].
    fn add_plan(&self, plan: Arc<dyn Plan>) -> Result<(), DriverPlanError>;
    /// See [`Driver::add_run`].
    ///
    /// # Errors
    /// As [`Driver::add_run`].
    fn add_run(&self, run: Run) -> Result<String, DriverPlanError>;
    /// See [`Driver::do_run`].
    fn do_run<'a>(
        &'a self,
        run_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), DriverPlanError>> + Send + 'a>>;
    /// Adds the driver's tools to the server being built. pmcp's `McpServer::register` takes the
    /// driver by value, so this consumes it: take the hooks first.
    fn register(self: Box<Self>, builder: pmcp::ServerBuilder) -> pmcp::ServerBuilder;
}

impl<D: Driver + pmcp::McpServer + Clone + Send + Sync + 'static> ErasedDriver for D {
    fn init(&self) {
        Driver::init(self);
    }

    fn coord_hooks(&self) -> Option<DriverHooks> {
        Driver::coord_hooks(self)
    }

    fn share(&self) -> Arc<dyn ErasedDriver> {
        Arc::new(self.clone())
    }

    fn driver_id(&self) -> String {
        Driver::id(self).to_string()
    }

    fn get_plan(&self, plan_id: &str) -> Option<Arc<dyn Plan>> {
        Driver::get_plan(self, plan_id)
    }

    fn get_plan_rev(&self, plan_id: &str, rev: u64) -> Option<Arc<dyn Plan>> {
        Driver::get_plan_rev(self, plan_id, rev)
    }

    fn get_run(&self, run_id: &str) -> Option<Arc<Run>> {
        Driver::get_run(self, run_id)
    }

    fn add_plan(&self, plan: Arc<dyn Plan>) -> Result<(), DriverPlanError> {
        Driver::add_plan(self, plan)
    }

    fn add_run(&self, run: Run) -> Result<String, DriverPlanError> {
        Driver::add_run(self, run)
    }

    fn do_run<'a>(
        &'a self,
        run_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), DriverPlanError>> + Send + 'a>> {
        Box::pin(Driver::do_run(self, run_id))
    }

    fn register(self: Box<Self>, builder: pmcp::ServerBuilder) -> pmcp::ServerBuilder {
        pmcp::McpServer::register(*self, builder)
    }
}

/// One registered driver: its name and how to make it from the settings (a plain function, so
/// nothing runs when the slice is built; the settings are given when a server is built).
pub struct DriverEntry {
    pub name: &'static str,
    pub make: fn(&hf_config::Settings) -> Box<dyn ErasedDriver>,
}

/// The registered drivers, in no particular order. A driver crate adds one with
/// `#[hf_driver::linkme::distributed_slice(hf_driver::DRIVERS)]` on a `static DriverEntry`.
#[linkme::distributed_slice]
pub static DRIVERS: [DriverEntry];

/// The registered drivers.
pub fn drivers() -> impl Iterator<Item = &'static DriverEntry> {
    DRIVERS.iter()
}
