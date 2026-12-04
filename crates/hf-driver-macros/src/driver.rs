//! `driver`: tags the `impl` block that holds a driver's steps.

use darling::{Error, FromMeta};
use proc_macro2::TokenStream;
use quote::quote;

/// The arguments of `#[driver(...)]`.
#[derive(Debug, Default, FromMeta)]
struct DriverArgs {
    /// The prefix of this driver's tool names. Other macros read it by calling `driver_prefix!()`.
    prefix: Option<String>,
}

/// With `prefix = "a11y"` it puts a `driver_prefix!()` macro in front of the block, expanding
/// into that string literal, for the macros that name the steps' tools. Otherwise the block goes
/// through as it came. A bad argument is a compile error placed in front of the block.
///
/// `driver_prefix` is a plain `macro_rules!`: two drivers in one module shadow each other.
pub fn driver(attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed = darling::ast::NestedMeta::parse_meta_list(attr)
        .map_err(Error::from)
        .and_then(|list| DriverArgs::from_list(&list));
    match parsed {
        Ok(DriverArgs {
            prefix: Some(prefix),
        }) => quote! {
            #[allow(unused_macros)]
            macro_rules! driver_prefix {
                () => {
                    #prefix
                };
            }
            #item
        },
        Ok(_) => item,
        Err(e) => {
            let mut out = e.write_errors();
            out.extend(item);
            out
        }
    }
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
