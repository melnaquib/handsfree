//! `step_coord`: the step's coordination aspect. To be described; empty for now.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;

/// Chained from `step_tool` with the parsed arguments and the item. Empty for now: the item goes
/// through as it came.
pub fn step_coord(_args: &StepProcArgs, item: TokenStream) -> TokenStream {
    item
}
