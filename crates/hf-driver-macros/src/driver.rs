//! `driver`: tags the `impl` block that holds a driver's steps.

use proc_macro2::TokenStream;

/// Empty for now: the block goes through as it came.
pub fn driver(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
