//! `mcp_tool`: puts pmcp's `#[mcp_tool]` on the step, with the `safety` group as its `annotations`.

use proc_macro2::TokenStream;
use quote::quote;

use crate::step_args::StepProcArgs;

/// Chained last from `step_tool`. Only the `safety` members that are set go into `annotations`.
/// pmcp's own `description` is mandatory and is not given here yet. The crate using the step needs
/// `pmcp` as a dependency: the attribute is named by full path (`::pmcp`).
pub fn mcp_tool(args: &StepProcArgs, item: TokenStream) -> TokenStream {
    let mut notes = Vec::new();
    if let Some(s) = &args.safety {
        if let Some(v) = s.read_only {
            notes.push(quote!(read_only = #v));
        }
        if let Some(v) = s.destructive {
            notes.push(quote!(destructive = #v));
        }
        if let Some(v) = s.idempotent {
            notes.push(quote!(idempotent = #v));
        }
        if let Some(v) = s.open_world {
            notes.push(quote!(open_world = #v));
        }
    }
    quote! {
        #[::pmcp::mcp_tool(annotations(#(#notes),*))]
        #item
    }
}
