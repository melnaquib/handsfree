//! The ops of the accessibility driver, registered with `hf_driver`, and its discovery calls.
//!
//! Read ops look at one window or node by id. Act ops are thin adapters: they parse the target
//! and arguments, build an [`Action`] and hand it to [`A11yDriver::execute`], the one enforcement
//! path (policy, approval, audit). `list_windows` and `search` are discovery, not ops: they issue
//! the ids the ops work on.

use std::sync::OnceLock;

use hf_driver::{
    op_act, op_read, parse_args, reply, step_act, step_read, BuildError, Discovery, Driver,
    DriverRunContext, OpError, OpResult, OpSet,
};
use serde::Deserialize;
use serde_json::Value;

use crate::action::{Action, FocusTarget};
use crate::driver::A11yDriver;
use crate::id::{NodeId, WindowId};
use crate::limits::Limits;
use crate::model::Fields;

type Ctx = DriverRunContext<A11yDriver>;

const DESCRIPTION: &str = "Accessibility driver (xa11y): windows, nodes and selectors; acts through one policy, approval and audit path";

fn build_ops() -> Result<OpSet<A11yDriver>, BuildError> {
    let mut set = OpSet::new(DESCRIPTION).with_discovery(Discovery {
        list_windows: true,
        search: true,
    });
    op_read!(set, window_info, node_info, tree);
    op_act!(
        set,
        focus,
        close_window,
        invoke,
        click,
        set_value,
        type_text,
        launch_program => "launch",
        open_target => "open",
        approve,
        handoff,
        checkpoint
    );
    Ok(set)
}

/// The ops are fixed, so they are built once. A registration error would leave the set empty;
/// a unit test pins that it does not happen.
fn registry() -> &'static OpSet<A11yDriver> {
    static OPS: OnceLock<OpSet<A11yDriver>> = OnceLock::new();
    OPS.get_or_init(|| build_ops().unwrap_or_else(|_| OpSet::new(DESCRIPTION)))
}

impl Driver for A11yDriver {
    /// A run shares this driver's provider and id table.
    type Run = A11yDriver;

    fn ops(&self) -> &OpSet<A11yDriver> {
        registry()
    }

    fn start_run(&self) -> Ctx {
        DriverRunContext::new(self.new_run())
    }

    fn sequence_approval(&self) -> hf_driver::ApprovalMode {
        self.acting_setup().policy.sequence_approval()
    }

    fn begin_plan(
        &self,
        ctx: &Ctx,
        steps: &[hf_driver::Step],
        mode: hf_driver::ApprovalMode,
    ) -> Result<(), OpError> {
        // The grant belongs to the run the ops run in.
        ctx.state.begin_plan(steps, mode).map_err(OpError::failed)
    }

    /// A launch or open whose program, arguments or target come from an earlier result was shown
    /// to the human only as a placeholder, so the plan approval does not cover it: it asks itself.
    fn before_step(&self, ctx: &Ctx, step: &hf_driver::Step, takes_refs: bool) {
        let covered = !(takes_refs && matches!(step.op.as_str(), "launch" | "open"));
        ctx.state
            .step_covered()
            .store(covered, std::sync::atomic::Ordering::SeqCst);
    }

    fn end_plan(&self, ctx: &Ctx) {
        ctx.state.end_plan();
    }

    /// All windows; starts a new snapshot generation, so ids issued earlier go stale.
    fn list_windows(&self, ctx: &Ctx, _args: Value) -> OpResult {
        // The inherent method, not this one.
        reply(&ctx.state.list_windows().map_err(OpError::failed)?)
    }

    /// An xa11y selector string, searched in the given windows or, with none, on the whole
    /// desktop (which starts a new snapshot generation).
    fn search(&self, ctx: &Ctx, selector: &str, args: Value) -> OpResult {
        let a: SearchArgs = parse_args(args)?;
        let fields = field_set(a.fields)?;
        let found = if a.windows.is_empty() {
            ctx.state.list_nodes(selector, &a.limits, &fields)
        } else {
            ctx.state
                .list_window_nodes_matching(&a.windows, selector, &a.limits, &fields)
        };
        reply(&found.map_err(OpError::failed)?)
    }
}

#[derive(Deserialize)]
struct SearchArgs {
    #[serde(default)]
    windows: Vec<WindowId>,
    #[serde(flatten)]
    limits: Limits,
    fields: Option<Vec<String>>,
}

/// Names the caller may ask for; the compact set by default.
fn field_set(names: Option<Vec<String>>) -> Result<Fields, OpError> {
    let Some(names) = names else {
        return Ok(Fields::compact());
    };
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    Fields::from_list(&refs).map_err(OpError::BadArgs)
}

// ---- read steps ------------------------------------------------------------------------------

/// Target: a window id.
#[step_read]
pub fn window_info(#[ctx] ctx: &Ctx, #[target] id: WindowId) -> OpResult {
    let info = ctx.state.window_infos(std::slice::from_ref(&id)).pop();
    reply(
        &info
            .ok_or(OpError::MissingTarget)?
            .map_err(OpError::failed)?,
    )
}

/// Target: a node id. Args: `fields`, `verbose`.
#[step_read]
pub fn node_info(
    #[ctx] ctx: &Ctx,
    #[target] id: NodeId,
    fields: Option<Vec<String>>,
    verbose: Option<bool>,
) -> OpResult {
    let info = ctx
        .state
        .node_infos(
            std::slice::from_ref(&id),
            &field_set(fields)?,
            verbose.unwrap_or(false),
        )
        .pop();
    reply(
        &info
            .ok_or(OpError::MissingTarget)?
            .map_err(OpError::failed)?,
    )
}

/// Target: a window id. Args: `depth`, `nodes`, `fields`. The window's tree, capped.
#[step_read]
pub fn tree(
    #[ctx] ctx: &Ctx,
    #[target] id: WindowId,
    depth: Option<usize>,
    nodes: Option<usize>,
    fields: Option<Vec<String>>,
) -> OpResult {
    let found = ctx.state.list_window_nodes(
        std::slice::from_ref(&id),
        &Limits { depth, nodes },
        &field_set(fields)?,
        None,
    );
    reply(&found.map_err(OpError::failed)?)
}

// ---- act steps -------------------------------------------------------------------------------

/// Every act step ends here: one path for policy, approval and audit.
fn run(ctx: &Ctx, action: Action) -> OpResult {
    reply(&ctx.state.execute(action).map_err(OpError::failed)?)
}

/// Target: a window id (bring it to the front) or a node id. Args: `expect_window`, the window
/// the caller believes owns the node.
#[step_act]
pub fn focus(#[ctx] ctx: &Ctx, #[target] id: NodeId, expect_window: Option<WindowId>) -> OpResult {
    // Windows are registered under handles starting with `w`.
    let target = if id.handle.starts_with('w') {
        FocusTarget::Window(WindowId::new(id.generation, id.handle))
    } else {
        FocusTarget::Node(id)
    };
    run(
        ctx,
        Action::Focus {
            target,
            expect_window,
        },
    )
}

/// Target: a window id. Closes the window: presses its Close button, else asks the platform.
/// The app may ask to save, so the result never says the window is gone.
#[step_act]
pub fn close_window(#[ctx] ctx: &Ctx, #[target] window: WindowId) -> OpResult {
    run(ctx, Action::CloseWindow { window })
}

/// Target: a node id. Args: `name` (the accessibility action), `expect_window`.
#[step_act]
pub fn invoke(
    #[ctx] ctx: &Ctx,
    #[target] node: NodeId,
    name: String,
    expect_window: Option<WindowId>,
) -> OpResult {
    run(
        ctx,
        Action::Invoke {
            node,
            name,
            expect_window,
        },
    )
}

/// Target: a node id. Args: `expect_window`.
#[step_act]
pub fn click(
    #[ctx] ctx: &Ctx,
    #[target] node: NodeId,
    expect_window: Option<WindowId>,
) -> OpResult {
    run(
        ctx,
        Action::Click {
            node,
            expect_window,
        },
    )
}

/// Target: a node id. Args: `value`, `expect_window`.
#[step_act]
pub fn set_value(
    #[ctx] ctx: &Ctx,
    #[target] node: NodeId,
    value: String,
    expect_window: Option<WindowId>,
) -> OpResult {
    run(
        ctx,
        Action::SetValue {
            node,
            value,
            expect_window,
        },
    )
}

/// Target: a node id, or none for the focused field. Args: `text`, `expect_window`.
#[step_act]
pub fn type_text(
    #[ctx] ctx: &Ctx,
    #[target] node: Option<NodeId>,
    text: String,
    expect_window: Option<WindowId>,
) -> OpResult {
    run(
        ctx,
        Action::Type {
            node,
            text,
            expect_window,
        },
    )
}

/// No target. Args: `program`, `args`.
#[step_act]
pub fn launch_program(#[ctx] ctx: &Ctx, program: String, args: Option<Vec<String>>) -> OpResult {
    run(
        ctx,
        Action::Launch {
            program,
            args: args.unwrap_or_default(),
        },
    )
}

/// No target. Args: `target` (a file or URL).
#[step_act]
pub fn open_target(#[ctx] ctx: &Ctx, target: String) -> OpResult {
    run(ctx, Action::Open { target })
}

/// No target. Args: `message`. Asks the human; only their grant succeeds.
#[step_act]
pub fn approve(#[ctx] ctx: &Ctx, message: String) -> OpResult {
    run(ctx, Action::Approve { message })
}

/// No target. Args: `message`. The human takes over and hands back.
#[step_act]
pub fn handoff(#[ctx] ctx: &Ctx, message: String) -> OpResult {
    run(ctx, Action::Handoff { message })
}

/// No target. Args: `message`. The human confirms a checkpoint.
#[step_act]
pub fn checkpoint(#[ctx] ctx: &Ctx, message: String) -> OpResult {
    run(ctx, Action::Checkpoint { message })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ops_register_without_conflicts() {
        let set = build_ops().unwrap_or_else(|e| panic!("{e}"));
        let caps = set.caps();
        assert_eq!(caps.read_ops, ["node_info", "tree", "window_info"]);
        assert_eq!(
            caps.act_ops,
            [
                "approve",
                "checkpoint",
                "click",
                "close_window",
                "focus",
                "handoff",
                "invoke",
                "launch",
                "open",
                "set_value",
                "type_text"
            ]
        );
        assert!(caps.discovery.list_windows && caps.discovery.search);
    }
}
