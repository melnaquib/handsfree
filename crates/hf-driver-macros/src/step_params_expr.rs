//! `step_params_expr`: Lets a parameter of a step be given as an expression computed when the step runs. Empty for now: the item
//! goes through as it came.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;

/// Chained from `step_read` and `step_act` with the parsed arguments and the item.
pub fn step_params_expr(_args: &StepProcArgs, item: TokenStream) -> TokenStream {
    item
}
