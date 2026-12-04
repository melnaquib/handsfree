//! `step_tool`: everything a step becomes as a tool, in one chain.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;
use crate::{mcp_tool, step_coord, step_doc};

/// Called by `step_read` and `step_act` with the parsed arguments and the item. In order:
/// `step_coord` (empty for now), `step_doc` and last `mcp_tool` (pmcp's macro, with `safety` as
/// its annotations). The step already takes one input struct, so the parameters are not wrapped.
pub fn step_tool(args: &StepProcArgs, item: TokenStream) -> TokenStream {
    let item = step_coord::step_coord(args, item);
    let item = step_doc::step_doc(args, item);
    mcp_tool::mcp_tool(args, item)
}

/// As [`step_tool`], for a method of a `#[driver]` block (see `mcp_tool::mcp_tool_method`), with
/// the tool's name when it is not the method's (a driver's prefix).
pub fn step_tool_method(args: &StepProcArgs, item: TokenStream, name: Option<&str>) -> TokenStream {
    let item = step_coord::step_coord(args, item);
    let item = step_doc::step_doc(args, item);
    mcp_tool::mcp_tool_method(args, item, name)
}
