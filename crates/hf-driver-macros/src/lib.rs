//! Attribute macros that tag the step functions of a driver.
//!
//! `#[step_read(...)]` marks a step that only looks, `#[step_act(...)]` one that can change
//! something. Both take the optional groups of [`step_args::StepProcArgs`] (`safety`, `limits`,
//! `security`, `plan`) and check them. They leave the function as it is for now: nothing reads
//! the arguments yet. Design: `docs/drivers/step-macros.md`.

mod step_args;

use darling::ast::NestedMeta;
use darling::{Error, FromMeta};
use proc_macro::TokenStream;
use step_args::StepProcArgs;

/// Tags a step that only looks. See the crate documentation.
#[proc_macro_attribute]
pub fn step_read(attr: TokenStream, item: TokenStream) -> TokenStream {
    tag(attr, item)
}

/// Tags a step that can change something. See the crate documentation.
#[proc_macro_attribute]
pub fn step_act(attr: TokenStream, item: TokenStream) -> TokenStream {
    tag(attr, item)
}

/// Checks the arguments and returns the function unchanged; a bad argument is a compile error
/// placed in front of it.
fn tag(attr: TokenStream, item: TokenStream) -> TokenStream {
    match parse(attr.into()) {
        Ok(_) => item,
        Err(e) => {
            let mut out = TokenStream::from(e.write_errors());
            out.extend(item);
            out
        }
    }
}

fn parse(attr: proc_macro2::TokenStream) -> darling::Result<StepProcArgs> {
    let list = NestedMeta::parse_meta_list(attr)?;
    let args = StepProcArgs::from_list(&list)?;
    if args.safety.as_ref().is_some_and(|s| s.read_only.is_some()) {
        return Err(Error::custom(
            "`read_only` is set by the tag (step_read or step_act); remove it",
        ));
    }
    Ok(args)
}
