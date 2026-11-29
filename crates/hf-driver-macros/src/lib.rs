//! Attribute macros that tag the step functions of a driver.
//!
//! `#[step_read(...)]` marks a step that only looks, `#[step_act(...)]` one that can change
//! something. Both parse their arguments with darling into [`step_args::StepProcArgs`] (the groups
//! `safety`, `limits`, `security`, `plan`), set `safety.read_only` from the tag, and then chain
//! three macros, each in its own file and each given the arguments and the item:
//! [`step_params_expr`], [`step_run_cxt`] and [`step_doc`], in that order. Those leave the function
//! as it is for now. Design: `docs/drivers/step-macros.md`.

mod step_args;
mod step_doc;
mod step_params_expr;
mod step_run_cxt;

use darling::ast::NestedMeta;
use darling::{Error, FromMeta};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use step_args::{StepProcArgs, StepSafetyArgs};

/// Tags a step that only looks. See the crate documentation.
#[proc_macro_attribute]
pub fn step_read(attr: TokenStream, item: TokenStream) -> TokenStream {
    tag(attr.into(), item.into(), true).into()
}

/// Tags a step that can change something. See the crate documentation.
#[proc_macro_attribute]
pub fn step_act(attr: TokenStream, item: TokenStream) -> TokenStream {
    tag(attr.into(), item.into(), false).into()
}

/// Parses the arguments, then runs the chain over the item. A bad argument is a compile error
/// placed in front of the item.
fn tag(attr: Tokens, item: Tokens, read_only: bool) -> Tokens {
    match parse(attr, read_only) {
        Ok(args) => chain(&args, item),
        Err(e) => {
            let mut out = e.write_errors();
            out.extend(item);
            out
        }
    }
}

/// The chain: each macro gets the arguments and the item the one before it gave back.
fn chain(args: &StepProcArgs, item: Tokens) -> Tokens {
    let item = step_params_expr::expand(args, item);
    let item = step_run_cxt::expand(args, item);
    step_doc::expand(args, item)
}

/// The arguments as written, plus `safety.read_only` from the tag. Writing `read_only` is an
/// error: the tag decides it.
fn parse(attr: Tokens, read_only: bool) -> darling::Result<StepProcArgs> {
    let list = NestedMeta::parse_meta_list(attr)?;
    let mut args = StepProcArgs::from_list(&list)?;
    if args.safety.as_ref().is_some_and(|s| s.read_only.is_some()) {
        return Err(Error::custom(
            "`read_only` is set by the tag (step_read or step_act); remove it",
        ));
    }
    args.safety
        .get_or_insert_with(StepSafetyArgs::default)
        .read_only = Some(read_only);
    Ok(args)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
