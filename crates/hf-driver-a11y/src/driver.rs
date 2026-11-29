//! The driver: its steps, registered by name.

use std::sync::OnceLock;

use hf_driver::{op_act, op_read, BuildError, Discovery, Driver, DriverRunContext, OpSet};

use crate::steps::*;

const DESCRIPTION: &str =
    "Accessibility driver (xa11y): read a window or node, focus, click, type, launch";

/// The accessibility driver. It holds nothing: a step acts on the target it is given.
#[derive(Debug, Default, Clone, Copy)]
pub struct A11yDriver;

fn build_ops() -> Result<OpSet<()>, BuildError> {
    let mut set = OpSet::new(DESCRIPTION).with_discovery(Discovery {
        list_windows: false,
        search: false,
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
        open_target => "open"
    );
    Ok(set)
}

/// The steps are fixed, so the set is built once. A registration error would leave it empty; a
/// unit test pins that it does not happen.
fn registry() -> &'static OpSet<()> {
    static OPS: OnceLock<OpSet<()>> = OnceLock::new();
    OPS.get_or_init(|| build_ops().unwrap_or_else(|_| OpSet::new(DESCRIPTION)))
}

impl Driver for A11yDriver {
    type Run = ();

    fn ops(&self) -> &OpSet<()> {
        registry()
    }

    fn start_run(&self) -> DriverRunContext<()> {
        DriverRunContext::empty()
    }

    // The plan hooks (`sequence_approval`, `begin_plan`, `before_step`, `end_plan`) are the
    // trait's: they do nothing yet.
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
