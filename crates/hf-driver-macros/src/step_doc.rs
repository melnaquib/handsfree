//! `step_doc`: Prepends the constant paragraph about expressions to the step's doc comment. Empty for now: the item
//! goes through as it came.

use proc_macro2::TokenStream;

use crate::step_args::StepProcArgs;

/// Chained from `step_read` and `step_act` with the parsed arguments and the item.
pub fn expand(_args: &StepProcArgs, item: TokenStream) -> TokenStream {
    item
}
