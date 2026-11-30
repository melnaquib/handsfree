//! `step_run_cxt`: Gives a step the run context (`driver_id`, `plan_id`, `run_id`, `step_idx`) it asks for. Empty for now: the item
//! goes through as it came.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;

/// Chained from `step_read` and `step_act` with the parsed arguments and the item.
pub fn step_run_cxt(_args: &StepProcArgs, item: TokenStream) -> TokenStream {
    item
}
