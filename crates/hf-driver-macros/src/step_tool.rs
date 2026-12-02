//! `step_tool`: everything a step becomes as a tool, in one chain.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;
use crate::{mcp_tool, step_coord, step_coord_args, step_doc};

/// Called by `step_read` and `step_act` with the parsed arguments and the item. In order:
/// `step_coord_args` (parameters as `OrExpr`, plus `run_cxt`), `step_coord` (empty for now),
/// `step_doc` and last `mcp_tool` (pmcp's macro, with `safety` as its annotations).
pub fn step_tool(args: &StepProcArgs, item: TokenStream) -> TokenStream {
    let item = step_coord_args::step_coord_args(item);
    let item = step_coord::step_coord(args, item);
    let item = step_doc::step_doc(args, item);
    mcp_tool::mcp_tool(args, item)
}
