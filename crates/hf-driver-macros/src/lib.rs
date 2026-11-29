//! Attribute macros for the step functions of a driver.
//!
//! `#[step_read(...)]` marks a step that only looks, `#[step_act(...)]` one that can change
//! something. Both take the optional groups of [`step_args::StepProcArgs`] (`safety`, `limits`,
//! `security`, `plan`) and check them; nothing reads them yet. Both also let the step take only
//! the parameters it needs, see [`step_fn`]. Use them through `hf_driver`, which re-exports them
//! and the crates the generated code names. Design: `docs/drivers/op-macros.md`.

mod step_args;
mod step_fn;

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

/// Checks the arguments and rewrites the function; a bad argument or parameter is a compile
/// error placed in front of the function as written.
fn tag(attr: TokenStream, item: TokenStream) -> TokenStream {
    let checked = parse(attr.into()).map_err(darling::Error::write_errors);
    let rewritten =
        checked.and_then(|_| step_fn::wrap(item.clone().into()).map_err(|e| e.to_compile_error()));
    match rewritten {
        Ok(tokens) => tokens.into(),
        Err(errors) => {
            let mut out = TokenStream::from(errors);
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
