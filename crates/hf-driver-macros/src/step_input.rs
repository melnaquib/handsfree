//! `step_input`: appends `run_cxt: Option<::hf_core::RunContext>` as the last field of a step
//! input struct. Called by `step_read_input` and `step_act_input`. It does not read or evaluate
//! the context; steps ignore it.

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned};
use venial::{parse_item, Fields, Item};

const FIELD: &str = "run_cxt";

/// The item with `run_cxt` added, or, when it is not a struct with named fields or already has
/// `run_cxt`, a compile error placed in front of the item.
pub fn step_input(item: TokenStream) -> TokenStream {
    match check(&item) {
        Ok(()) => append(item),
        Err((span, message)) => {
            let mut out = quote_spanned!(span=> compile_error!(#message););
            out.extend(item);
            out
        }
    }
}

/// Checks the item is a struct with named fields and no `run_cxt`.
fn check(item: &TokenStream) -> Result<(), (Span, String)> {
    let parsed = parse_item(item.clone()).map_err(|e| (e.span(), e.to_string()))?;
    let Item::Struct(s) = &parsed else {
        let (span, name) = name_of(&parsed);
        return Err((
            span,
            format!("step_input: `{name}` must be a struct with named fields"),
        ));
    };
    match &s.fields {
        Fields::Named(named) => {
            if named.fields.items().any(|f| f.name == FIELD) {
                return Err((
                    s.name.span(),
                    format!(
                        "step_input: `{}` already has a field `{FIELD}`; the macro adds it",
                        s.name
                    ),
                ));
            }
            Ok(())
        }
        _ => Err((
            s.name.span(),
            format!(
                "step_input: `{}` must be a struct with named fields",
                s.name
            ),
        )),
    }
}

fn name_of(item: &Item) -> (Span, String) {
    item.name().map_or_else(
        || (Span::call_site(), "item".to_owned()),
        |n| (n.span(), n.to_string()),
    )
}

/// Puts the field before the closing brace, which ends a struct with named fields.
fn append(item: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = item.into_iter().collect();
    let Some(TokenTree::Group(body)) = tokens.pop() else {
        return tokens.into_iter().collect();
    };
    let mut inner: Vec<TokenTree> = body.stream().into_iter().collect();
    let has_comma = matches!(inner.last(), Some(TokenTree::Punct(p)) if p.as_char() == ',');
    if !inner.is_empty() && !has_comma {
        inner.push(TokenTree::Punct(proc_macro2::Punct::new(
            ',',
            proc_macro2::Spacing::Alone,
        )));
    }
    let mut stream: TokenStream = inner.into_iter().collect();
    stream.extend(quote! {
        #[doc = " Only set when the step runs as part of a plan."]
        pub run_cxt: Option<::hf_core::RunContext>,
    });
    let mut group = Group::new(Delimiter::Brace, stream);
    group.set_span(body.span());
    tokens.push(TokenTree::Group(group));
    tokens.into_iter().collect()
}

#[cfg(test)]
#[path = "step_input_tests.rs"]
mod tests;
