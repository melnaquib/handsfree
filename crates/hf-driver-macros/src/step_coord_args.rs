//! `step_coord_args`: turns a function's parameters into the arguments of a tool call.

use proc_macro2::{Ident, Punct, Spacing::Alone, Span, TokenStream};
use quote::{quote, ToTokens};
use venial::{parse_item, FnParam, FnTypedParam, Item, TypeExpr};

fn ty(ts: TokenStream) -> TypeExpr {
    TypeExpr {
        tokens: ts.into_iter().collect(),
    }
}

/// Wraps every typed param `x: T` as `x: OrExpr<T>` and appends `run_cxt: Option<RunContext>`.
/// Both types are named by full path (`::hf_core`), so the crate using the macro depends on `hf-core`.
pub fn step_coord_args(item: TokenStream) -> TokenStream {
    let Ok(Item::Function(mut f)) = parse_item(item) else {
        return quote!(compile_error!("step_coord_args: expected a fn"););
    };
    for (p, _) in f.params.iter_mut() {
        if let FnParam::Typed(t) = p {
            let old = &t.ty;
            t.ty = ty(quote!(::hf_core::OrExpr<#old>));
        }
    }
    let run_cxt = FnTypedParam {
        attributes: vec![],
        tk_mut: None,
        name: Ident::new("run_cxt", Span::call_site()),
        tk_colon: Punct::new(':', Alone),
        ty: ty(quote!(Option<::hf_core::RunContext>)),
    };
    f.params
        .push(FnParam::Typed(run_cxt), Some(Punct::new(',', Alone)));
    f.into_token_stream()
}
