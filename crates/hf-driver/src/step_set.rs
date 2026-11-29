//! Ops: plain functions registered by name into two maps, read and act.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Serialize;

use crate::error::BuildError;
use crate::{DriverRunContext, StepResult};

/// A registered step: an optional target id (the step decides what it means), its arguments as JSON
/// (`null` when there are none) and the run context, if there is one.
pub type StepFn<R> = Arc<
    dyn Fn(Option<&str>, serde_json::Value, Option<&DriverRunContext<R>>) -> StepResult
        + Send
        + Sync,
>;

/// Marker: an step written without the run context, `fn(target, args)`.
#[derive(Debug, Clone, Copy)]
pub struct WithoutCtx;
/// Marker: an step written with the optional run context, `fn(target, args, ctx)`.
#[derive(Debug, Clone, Copy)]
pub struct WithCtx;

/// Anything that can be registered as an step. Plain functions of two arguments (target, args) or
/// three (target, args, optional context) qualify; the registration macros add the missing
/// context parameter. `M` only keeps the two impls apart.
pub trait IntoStep<R, M>: Send + Sync + 'static {
    fn into_step(self) -> StepFn<R>;
}

impl<R: 'static, F> IntoStep<R, WithoutCtx> for F
where
    F: Fn(Option<&str>, serde_json::Value) -> StepResult + Send + Sync + 'static,
{
    fn into_step(self) -> StepFn<R> {
        Arc::new(move |target, args, _ctx| self(target, args))
    }
}

impl<R: 'static, F> IntoStep<R, WithCtx> for F
where
    F: Fn(Option<&str>, serde_json::Value, Option<&DriverRunContext<R>>) -> StepResult
        + Send
        + Sync
        + 'static,
{
    fn into_step(self) -> StepFn<R> {
        Arc::new(self)
    }
}

/// Whether an step only looks or acts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Read,
    Act,
}

/// Which discovery calls a driver supports. Declared, not inferred from default impls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Discovery {
    pub list_windows: bool,
    pub search: bool,
}

/// What a driver supports, as reported to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DriverCaps {
    pub description: String,
    pub read_steps: Vec<&'static str>,
    pub act_steps: Vec<&'static str>,
    pub discovery: Discovery,
}

/// The registered steps of one driver, with its description.
pub struct StepSet<R> {
    description: String,
    discovery: Discovery,
    read: BTreeMap<&'static str, StepFn<R>>,
    act: BTreeMap<&'static str, StepFn<R>>,
}

impl<R> StepSet<R> {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            discovery: Discovery::default(),
            read: BTreeMap::new(),
            act: BTreeMap::new(),
        }
    }

    /// Declares the discovery calls the driver supports.
    #[must_use]
    pub fn with_discovery(mut self, discovery: Discovery) -> Self {
        self.discovery = discovery;
        self
    }

    /// Registers a read step. Prefer the [`steps_read!`](crate::steps_read) macro.
    ///
    /// # Errors
    /// The name is already taken by a read or an act step.
    pub fn add_read<M>(
        &mut self,
        name: &'static str,
        step: impl IntoStep<R, M>,
    ) -> Result<(), BuildError> {
        self.check_free(name)?;
        self.read.insert(name, step.into_step());
        Ok(())
    }

    /// Registers an act step. Prefer the [`steps_act!`](crate::steps_act) macro.
    ///
    /// # Errors
    /// The name is already taken by a read or an act step.
    pub fn add_act<M>(
        &mut self,
        name: &'static str,
        step: impl IntoStep<R, M>,
    ) -> Result<(), BuildError> {
        self.check_free(name)?;
        self.act.insert(name, step.into_step());
        Ok(())
    }

    fn check_free(&self, name: &'static str) -> Result<(), BuildError> {
        if self.read.contains_key(name) || self.act.contains_key(name) {
            return Err(BuildError::DuplicateStep(name));
        }
        Ok(())
    }

    /// The step of this name and which map it is in. Lookup only: running it, and in which order,
    /// is up to the driver executing the plan.
    pub fn find(&self, name: &str) -> Option<(StepKind, &StepFn<R>)> {
        if let Some(step) = self.read.get(name) {
            return Some((StepKind::Read, step));
        }
        self.act.get(name).map(|step| (StepKind::Act, step))
    }

    pub fn caps(&self) -> DriverCaps {
        DriverCaps {
            description: self.description.clone(),
            read_steps: self.read.keys().copied().collect(),
            act_steps: self.act.keys().copied().collect(),
            discovery: self.discovery,
        }
    }
}

/// The name an step is registered under: the function's name, or the given one.
#[doc(hidden)]
#[macro_export]
macro_rules! step_name {
    ($f:ident) => {
        stringify!($f)
    };
    ($f:ident => $name:literal) => {
        $name
    };
}

/// Registers read steps into an [`StepSet`], by function name or `function => "name"`. Use inside a
/// function that returns `Result<_, BuildError>`.
///
/// ```
/// use hf_driver::{steps_read, BuildError, DriverRunContext, StepResult, StepSet};
///
/// fn ping(_: Option<&str>, _: serde_json::Value) -> StepResult {
///     Ok(serde_json::json!("pong"))
/// }
///
/// fn steps() -> Result<StepSet<()>, BuildError> {
///     let mut set = StepSet::new("example");
///     steps_read!(set, ping, ping => "hello");
///     Ok(set)
/// }
/// # let caps = steps().unwrap().caps();
/// # assert_eq!(caps.read_steps, ["hello", "ping"]);
/// ```
#[macro_export]
macro_rules! steps_read {
    ($set:expr, $($f:ident $(=> $name:literal)?),+ $(,)?) => {
        $( $set.add_read($crate::step_name!($f $(=> $name)?), $f)?; )+
    };
}

/// Registers act steps into an [`StepSet`], like [`steps_read!`]. Read and act steps do the same thing
/// mechanically; the maps are kept apart so a driver knows which steps can change anything.
#[macro_export]
macro_rules! steps_act {
    ($set:expr, $($f:ident $(=> $name:literal)?),+ $(,)?) => {
        $( $set.add_act($crate::step_name!($f $(=> $name)?), $f)?; )+
    };
}
