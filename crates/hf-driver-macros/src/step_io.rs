//! `step_read_input`, `step_act_input`, `step_read_output` and `step_act_output`: tag the struct a
//! step takes and the struct it returns. The two input tags run `step_input`, which adds
//! `run_cxt`; the two output tags do nothing: the struct goes through as it came.

use proc_macro2::TokenStream;

use crate::step_input::step_input;

/// Shared by `step_read_input` and `step_act_input`.
pub fn step_io_input(_attr: TokenStream, item: TokenStream) -> TokenStream {
    step_input(item)
}

/// Shared by `step_read_output` and `step_act_output`.
pub fn step_io_output(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
