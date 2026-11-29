//! Ops: plain functions registered by name into two maps, read and act.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::Serialize;

use crate::error::BuildError;
use crate::{DriverRunContext, OpResult};

/// A registered op: an optional target id (the op decides what it means), its arguments as JSON
/// (`null` when there are none) and the run context, if there is one.
pub type OpFn<R> = Arc<
    dyn Fn(Option<&str>, serde_json::Value, Option<&DriverRunContext<R>>) -> OpResult + Send + Sync,
>;

/// Marker: an op written without the run context, `fn(target, args)`.
#[derive(Debug, Clone, Copy)]
pub struct WithoutCtx;
/// Marker: an op written with the optional run context, `fn(target, args, ctx)`.
#[derive(Debug, Clone, Copy)]
pub struct WithCtx;

/// Anything that can be registered as an op. Plain functions of two arguments (target, args) or
/// three (target, args, optional context) qualify; the registration macros add the missing
/// context parameter. `M` only keeps the two impls apart.
pub trait IntoOp<R, M>: Send + Sync + 'static {
    fn into_op(self) -> OpFn<R>;
}

impl<R: 'static, F> IntoOp<R, WithoutCtx> for F
where
    F: Fn(Option<&str>, serde_json::Value) -> OpResult + Send + Sync + 'static,
{
    fn into_op(self) -> OpFn<R> {
        Arc::new(move |target, args, _ctx| self(target, args))
    }
}

impl<R: 'static, F> IntoOp<R, WithCtx> for F
where
    F: Fn(Option<&str>, serde_json::Value, Option<&DriverRunContext<R>>) -> OpResult
        + Send
        + Sync
        + 'static,
{
    fn into_op(self) -> OpFn<R> {
        Arc::new(self)
    }
}

/// Whether an op only looks or acts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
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
    pub read_ops: Vec<&'static str>,
    pub act_ops: Vec<&'static str>,
    pub discovery: Discovery,
}

/// The registered ops of one driver, with its description.
pub struct OpSet<R> {
    description: String,
    discovery: Discovery,
    read: BTreeMap<&'static str, OpFn<R>>,
    act: BTreeMap<&'static str, OpFn<R>>,
}

impl<R> OpSet<R> {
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

    /// Registers a read op. Prefer the [`op_read!`](crate::op_read) macro.
    ///
    /// # Errors
    /// The name is already taken by a read or an act op.
    pub fn add_read<M>(
        &mut self,
        name: &'static str,
        op: impl IntoOp<R, M>,
    ) -> Result<(), BuildError> {
        self.check_free(name)?;
        self.read.insert(name, op.into_op());
        Ok(())
    }

    /// Registers an act op. Prefer the [`op_act!`](crate::op_act) macro.
    ///
    /// # Errors
    /// The name is already taken by a read or an act op.
    pub fn add_act<M>(
        &mut self,
        name: &'static str,
        op: impl IntoOp<R, M>,
    ) -> Result<(), BuildError> {
        self.check_free(name)?;
        self.act.insert(name, op.into_op());
        Ok(())
    }

    fn check_free(&self, name: &'static str) -> Result<(), BuildError> {
        if self.read.contains_key(name) || self.act.contains_key(name) {
            return Err(BuildError::DuplicateOp(name));
        }
        Ok(())
    }

    /// The op of this name and which map it is in. Lookup only: running it, and in which order,
    /// is up to the driver executing the plan.
    pub fn find(&self, name: &str) -> Option<(OpKind, &OpFn<R>)> {
        if let Some(op) = self.read.get(name) {
            return Some((OpKind::Read, op));
        }
        self.act.get(name).map(|op| (OpKind::Act, op))
    }

    pub fn caps(&self) -> DriverCaps {
        DriverCaps {
            description: self.description.clone(),
            read_ops: self.read.keys().copied().collect(),
            act_ops: self.act.keys().copied().collect(),
            discovery: self.discovery,
        }
    }
}

/// The name an op is registered under: the function's name, or the given one.
#[doc(hidden)]
#[macro_export]
macro_rules! op_name {
    ($f:ident) => {
        stringify!($f)
    };
    ($f:ident => $name:literal) => {
        $name
    };
}

/// Registers tagged steps ([`step_read`](crate::step_read), [`step_act`](crate::step_act)) as read
/// ops into an [`OpSet`], by function name or `function => "name"`. Use inside a function that
/// returns `Result<_, BuildError>`.
///
/// ```
/// use hf_driver::{op_read, step_read, BuildError, OpResult, OpSet};
///
/// #[step_read]
/// fn ping() -> OpResult {
///     Ok(serde_json::json!("pong"))
/// }
///
/// fn ops() -> Result<OpSet<()>, BuildError> {
///     let mut set = OpSet::new("example");
///     op_read!(set, ping, ping => "hello");
///     Ok(set)
/// }
/// # fn main() {
/// # let caps = ops().unwrap().caps();
/// # assert_eq!(caps.read_ops, ["hello", "ping"]);
/// # }
/// ```
#[macro_export]
macro_rules! op_read {
    ($set:expr, $($f:ident $(=> $name:literal)?),+ $(,)?) => {
        $( $set.add_read($crate::op_name!($f $(=> $name)?), $f::op)?; )+
    };
}

/// Registers act ops into an [`OpSet`], like [`op_read!`]. Read and act ops do the same thing
/// mechanically; the maps are kept apart so a driver knows which ops can change anything.
#[macro_export]
macro_rules! op_act {
    ($set:expr, $($f:ident $(=> $name:literal)?),+ $(,)?) => {
        $( $set.add_act($crate::op_name!($f $(=> $name)?), $f::op)?; )+
    };
}
