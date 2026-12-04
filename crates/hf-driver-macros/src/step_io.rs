//! `step_read_input`, `step_read_output`, `step_act_input` and `step_act_output`: tag the struct a
//! step takes and the struct it returns. Empty for now: the struct goes through as it came.

use proc_macro2::TokenStream;

/// Shared by the four tags.
pub fn step_io(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
