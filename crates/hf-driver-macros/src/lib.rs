//! Attribute macros that tag the step functions of a driver.
//!
//! `#[step_read(...)]` marks a step that only looks, `#[step_act(...)]` one that can change
//! something. Both parse their arguments with darling into [`step_args::StepProcArgs`] (the groups
//! `safety`, `limits`, `security`, `plan`), set `safety.read_only` from the tag, and then chain
//! three macros, each in its own file and each given the arguments and the item:
//! [`step_params_expr`], [`step_run_cxt`] and [`step_doc`], in that order. Those leave the function
//! as it is for now. Each of the three is also a macro of its own, for a function that is not a
//! step. Design: `docs/drivers/step-macros.md`.

mod driver;
mod step_args;
mod step_doc;
mod step_params_expr;
mod step_run_cxt;
mod tool_args;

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

/// Runs `step_params_expr` on its own, with the same arguments as `step_read` and `step_act`
/// (`read_only` stays unset: no tag decides it here).
#[proc_macro_attribute]
pub fn step_params_expr(attr: TokenStream, item: TokenStream) -> TokenStream {
    alone(attr.into(), item.into(), step_params_expr::step_params_expr).into()
}

/// Runs `step_run_cxt` on its own, with the same arguments as `step_read` and `step_act`.
#[proc_macro_attribute]
pub fn step_run_cxt(attr: TokenStream, item: TokenStream) -> TokenStream {
    alone(attr.into(), item.into(), step_run_cxt::step_run_cxt).into()
}

/// Runs `step_doc` on its own, with the same arguments as `step_read` and `step_act`.
#[proc_macro_attribute]
pub fn step_doc(attr: TokenStream, item: TokenStream) -> TokenStream {
    alone(attr.into(), item.into(), step_doc::step_doc).into()
}

/// Tags the `impl` block of a driver: the steps in it are tagged with `step_read` and `step_act`.
/// Empty for now: the block goes through as it came.
#[proc_macro_attribute]
pub fn driver(attr: TokenStream, item: TokenStream) -> TokenStream {
    driver::driver(attr.into(), item.into()).into()
}

/// Wraps every parameter `x: T` of the function as `x: OrExpr<T>` and appends
/// `run_cxt: Option<RunContext>`, both from `::hf_core`.
#[proc_macro_attribute]
pub fn tool_args(_attr: TokenStream, item: TokenStream) -> TokenStream {
    tool_args::tool_args(item.into()).into()
}

/// Parses the arguments for a chained macro used by itself, then runs it. A bad argument is a
/// compile error placed in front of the item.
fn alone(attr: Tokens, item: Tokens, run: fn(&StepProcArgs, Tokens) -> Tokens) -> Tokens {
    let parsed = NestedMeta::parse_meta_list(attr)
        .map_err(Error::from)
        .and_then(|list| StepProcArgs::from_list(&list));
    match parsed {
        Ok(args) => run(&args, item),
        Err(e) => {
            let mut out = e.write_errors();
            out.extend(item);
            out
        }
    }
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
    let item = step_params_expr::step_params_expr(args, item);
    let item = step_run_cxt::step_run_cxt(args, item);
    step_doc::step_doc(args, item)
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
