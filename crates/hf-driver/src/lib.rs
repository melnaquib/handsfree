//! Shared driver machinery. A driver is one per platform. It receives a plan as is and executes
//! it (a single op, a sequence, an FSM, a decision tree...); nothing here interprets plans.
//!
//! What this crate holds: ops as plain functions registered by name into a read map and an act
//! map ([`op_read!`], [`op_act!`], [`OpSet`]), the caps a driver reports ([`DriverCaps`]) and the
//! per-run context ([`DriverRunContext`]). Finding things (`list_windows`, `search`) is not an op:
//! it is discovery, a [`Driver`] method with a default that says "unsupported".

mod error;
mod ops;
mod sequence;

use std::fmt::Display;
use std::str::FromStr;

use serde::de::DeserializeOwned;
use serde::Serialize;

pub use error::{BuildError, OpError, OpResult};
pub use hf_driver_macros::{step_act, step_read};
pub use ops::{Discovery, DriverCaps, IntoOp, OpFn, OpKind, OpSet, WithCtx, WithoutCtx};
pub use sequence::{run_sequence, ApprovalMode, SequenceError, Step};

/// The crates the code of [`step_act`] and [`step_read`] names, so a driver need not depend on them.
#[doc(hidden)]
pub use {serde, serde_json};

/// Per-session state shared by the runs of a session. Empty for now.
#[derive(Debug, Default, Clone)]
pub struct ToolSession {}

/// What an op gets: the session and the driver's own per-run state `R`.
#[derive(Debug, Clone, Default)]
pub struct DriverRunContext<R = ()> {
    pub session: ToolSession,
    pub state: R,
}

impl<R> DriverRunContext<R> {
    pub fn new(state: R) -> Self {
        Self {
            session: ToolSession::default(),
            state,
        }
    }
}

impl<R: Default> DriverRunContext<R> {
    /// An empty session and a default `Run`: what a driver without run state starts.
    pub fn empty() -> Self {
        Self::new(R::default())
    }
}

/// A driver: its ops, how a run starts, and the discovery calls it may support.
pub trait Driver {
    /// What a run of this driver needs (a provider handle, an id table...).
    type Run;

    /// The registered ops and the description.
    fn ops(&self) -> &OpSet<Self::Run>;

    /// Starts a run and provides its context. A driver without run state returns
    /// [`DriverRunContext::empty`]; one that carries state (a provider handle, an id table) puts
    /// it in the context here.
    ///
    /// Rust cannot give this a default body: a default would have to build a `Run` out of
    /// nothing, which only works when `Run: Default`, and a bound on the method would then bind
    /// every caller.
    fn start_run(&self) -> DriverRunContext<Self::Run>;

    /// Lists the top-level windows. A discovery call, not an op.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it.
    fn list_windows(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _args: serde_json::Value,
    ) -> OpResult {
        Err(OpError::Unsupported("list_windows"))
    }

    /// Finds nodes with a selector string. A discovery call, not an op.
    ///
    /// # Errors
    /// `Unsupported` unless the driver overrides it.
    fn search(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _selector: &str,
        _args: serde_json::Value,
    ) -> OpResult {
        Err(OpError::Unsupported("search"))
    }

    /// How [`run_sequence`] is approved unless the caller asks for stricter. A driver that has no
    /// approvals of its own leaves this at the default.
    fn sequence_approval(&self) -> ApprovalMode {
        ApprovalMode::default()
    }

    /// Called once before a sequence runs, after its steps were checked. A driver that asks the
    /// human, or loosens its per-op asking for the plan, does it here; an error stops the
    /// sequence before any step runs.
    ///
    /// # Errors
    /// The plan was not approved.
    fn begin_plan(
        &self,
        _ctx: &DriverRunContext<Self::Run>,
        _steps: &[Step],
        _mode: ApprovalMode,
    ) -> Result<(), OpError> {
        Ok(())
    }

    /// Called before each step of a sequence. `takes_refs` is true when the step takes values from
    /// earlier results (`$op[N]`): what the human approved for it was only a placeholder, so a
    /// driver may decide that the plan approval does not stand in for the step's own approval.
    fn before_step(&self, _ctx: &DriverRunContext<Self::Run>, _step: &Step, _takes_refs: bool) {}

    /// Called after the sequence ended, however it ended, also when a step panics. Undoes what
    /// [`Driver::begin_plan`] set.
    fn end_plan(&self, _ctx: &DriverRunContext<Self::Run>) {}

    /// What this driver supports: the registered op names and the declared discovery calls.
    fn driver_caps(&self) -> DriverCaps {
        self.ops().caps()
    }
}

/// The target as a typed id, or `MissingTarget` / `BadTarget`.
///
/// # Errors
/// No target was given, or it does not parse as `T`.
pub fn require_target<T>(target: Option<&str>) -> Result<T, OpError>
where
    T: FromStr,
    T::Err: Display,
{
    let text = target.ok_or(OpError::MissingTarget)?;
    text.parse()
        .map_err(|e: T::Err| OpError::BadTarget(e.to_string()))
}

/// The arguments as `A`; `null` counts as an empty object, so an op whose fields are all optional
/// can be called without arguments.
///
/// # Errors
/// `BadArgs` with the parser's message.
pub fn parse_args<A: DeserializeOwned>(args: serde_json::Value) -> Result<A, OpError> {
    let args = if args.is_null() {
        serde_json::json!({})
    } else {
        args
    };
    serde_json::from_value(args).map_err(|e| OpError::BadArgs(e.to_string()))
}

/// An op's output as JSON.
///
/// # Errors
/// The value cannot be serialized.
pub fn reply<T: Serialize>(value: &T) -> OpResult {
    serde_json::to_value(value).map_err(OpError::failed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde::Deserialize;
    use serde_json::{json, Value};

    fn echo(target: Option<&str>, _: Value) -> OpResult {
        Ok(json!(target))
    }
    fn other(_: Option<&str>, _: Value, _: Option<&DriverRunContext>) -> OpResult {
        Ok(Value::Null)
    }

    fn two_maps() -> Result<OpSet<()>, BuildError> {
        let mut set = OpSet::new("test driver");
        op_read!(set, echo);
        op_act!(set, other, third => "renamed");
        Ok(set)
    }
    fn third(_: Option<&str>, _: Value) -> OpResult {
        Ok(Value::Null)
    }

    #[test]
    fn names_default_to_the_function_name_and_can_be_renamed() {
        let caps = two_maps().unwrap().caps();
        assert_eq!(caps.read_ops, ["echo"]);
        assert_eq!(caps.act_ops, ["other", "renamed"]);
        assert_eq!(caps.description, "test driver");
    }

    #[test]
    fn find_says_which_map_an_op_is_in() {
        let set = two_maps().unwrap();
        assert_eq!(set.find("echo").unwrap().0, OpKind::Read);
        assert_eq!(set.find("renamed").unwrap().0, OpKind::Act);
        assert!(set.find("nope").is_none());
        let (_, op) = set.find("echo").unwrap();
        let out = op(Some("g1:n1"), Value::Null, Some(&DriverRunContext::new(()))).unwrap();
        assert_eq!(out, json!("g1:n1"));
    }

    #[test]
    fn one_name_cannot_be_in_both_maps_or_twice() {
        let mut set = OpSet::<()>::new("d");
        set.add_read("x", echo).unwrap();
        assert_eq!(set.add_act("x", other), Err(BuildError::DuplicateOp("x")));
        assert_eq!(set.add_read("x", other), Err(BuildError::DuplicateOp("x")));
    }

    #[test]
    fn the_macro_fails_on_a_duplicate() {
        fn build() -> Result<OpSet<()>, BuildError> {
            let mut set = OpSet::new("d");
            op_read!(set, echo);
            op_act!(set, other => "echo");
            Ok(set)
        }
        assert_eq!(build().err(), Some(BuildError::DuplicateOp("echo")));
    }

    #[test]
    fn discovery_is_declared_not_inferred() {
        let set = OpSet::<()>::new("d").with_discovery(Discovery {
            list_windows: true,
            search: false,
        });
        let caps = set.caps();
        assert!(caps.discovery.list_windows && !caps.discovery.search);
        assert!(!OpSet::<()>::new("d").caps().discovery.list_windows);
    }

    struct Bare(OpSet<()>);
    impl Driver for Bare {
        type Run = ();
        fn ops(&self) -> &OpSet<()> {
            &self.0
        }
        fn start_run(&self) -> DriverRunContext<()> {
            DriverRunContext::empty()
        }
    }

    #[test]
    fn a_driver_without_run_state_gets_an_empty_context_and_unsupported_discovery() {
        let d = Bare(two_maps().unwrap());
        let ctx = d.start_run();
        assert!(matches!(
            d.list_windows(&ctx, Value::Null),
            Err(OpError::Unsupported("list_windows"))
        ));
        assert!(matches!(
            d.search(&ctx, "button", Value::Null),
            Err(OpError::Unsupported("search"))
        ));
        assert_eq!(d.driver_caps().read_ops, ["echo"]);
    }

    struct Counter(OpSet<u32>);
    impl Driver for Counter {
        type Run = u32;
        fn ops(&self) -> &OpSet<u32> {
            &self.0
        }
        fn start_run(&self) -> DriverRunContext<u32> {
            DriverRunContext::new(7)
        }
    }

    #[test]
    fn start_run_can_be_overridden_to_carry_state() {
        let d = Counter(OpSet::new("c"));
        assert_eq!(d.start_run().state, 7);
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct Args {
        #[serde(default)]
        depth: Option<u32>,
    }

    #[test]
    fn null_args_are_an_empty_object_and_bad_args_are_typed() {
        assert_eq!(
            parse_args::<Args>(Value::Null).unwrap(),
            Args { depth: None }
        );
        assert_eq!(
            parse_args::<Args>(json!({"depth": 3})).unwrap(),
            Args { depth: Some(3) }
        );
        assert!(matches!(
            parse_args::<Args>(json!({"depth": "x"})),
            Err(OpError::BadArgs(_))
        ));
    }

    #[test]
    fn targets_are_parsed_once() {
        assert_eq!(require_target::<u32>(Some("5")).unwrap(), 5);
        assert!(matches!(
            require_target::<u32>(None),
            Err(OpError::MissingTarget)
        ));
        assert!(matches!(
            require_target::<u32>(Some("x")),
            Err(OpError::BadTarget(_))
        ));
    }
}
