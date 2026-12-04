//! `driver`: tags the `impl` block that holds a driver's steps.

use darling::{Error, FromMeta};
use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::{quote, ToTokens};
use venial::{parse_item, AttributeValue, ImplMember, Item};

/// The arguments of `#[driver(...)]`.
#[derive(Debug, Default, FromMeta)]
struct DriverArgs {
    /// The prefix of this driver's tool names. Other macros read it by calling `driver_prefix!()`.
    prefix: Option<String>,
}

/// Expands a driver's `impl` block. Each method tagged `step_read` or `step_act` goes through the
/// step chain here, because pmcp's `#[mcp_server]` on the block expands first and would never see
/// the tags. The block is then marked `#[::pmcp::mcp_server]`. With `prefix = "a11y"` the tools are
/// named `a11y_<method>`, and a `driver_prefix!()` macro, expanding into the prefix, is defined in
/// front of the block for the macros that need it. Untagged methods go through as they are. A bad
/// argument is a compile error placed in front of the block.
///
/// `driver_prefix` is a plain `macro_rules!`: two drivers in one module shadow each other.
pub fn driver(attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed = darling::ast::NestedMeta::parse_meta_list(attr)
        .map_err(Error::from)
        .and_then(|list| DriverArgs::from_list(&list));
    let args = match parsed {
        Ok(args) => args,
        Err(e) => {
            let mut out = e.write_errors();
            out.extend(item);
            return out;
        }
    };
    let prefix_macro = args.prefix.as_ref().map(|prefix| {
        quote! {
            #[allow(unused_macros)]
            macro_rules! driver_prefix {
                () => {
                    #prefix
                };
            }
        }
    });
    match steps_expanded(item.clone(), args.prefix.as_deref()) {
        Ok(block) => quote! {
            #prefix_macro
            #[::pmcp::mcp_server]
            #block
        },
        Err(e) => {
            let mut out = e.write_errors();
            out.extend(item);
            out
        }
    }
}

/// The block with each tagged method run through the step chain.
fn steps_expanded(item: TokenStream, prefix: Option<&str>) -> darling::Result<TokenStream> {
    let Ok(Item::Impl(mut block)) = parse_item(item) else {
        return Err(Error::custom("driver: expected an impl block"));
    };
    let mut members = Vec::new();
    let mut errors = Error::accumulator();
    for member in std::mem::take(&mut block.body_items) {
        let ImplMember::AssocFunction(mut f) = member else {
            members.push(member.to_token_stream());
            continue;
        };
        let tag = f.attributes.iter().position(|a| {
            a.get_single_path_segment()
                .is_some_and(|i| i == "step_read" || i == "step_act")
        });
        let Some(tag) = tag else {
            members.push(f.to_token_stream());
            continue;
        };
        let attr = f.attributes.remove(tag);
        let read_only = attr
            .get_single_path_segment()
            .is_some_and(|i| i == "step_read");
        let tokens = match &attr.value {
            AttributeValue::Group(_, tokens) => tokens.iter().cloned().collect(),
            _ => TokenStream::new(),
        };
        let name = prefix.map(|p| format!("{p}_{}", f.name));
        if let Some(step_args) = errors.handle(crate::parse(tokens, read_only)) {
            members.push(crate::step_tool::step_tool_method(
                &step_args,
                f.to_token_stream(),
                name.as_deref(),
            ));
        }
    }
    errors.finish()?;
    // The block's tokens end with its braces: put the members in them.
    let mut tokens: Vec<TokenTree> = block.to_token_stream().into_iter().collect();
    tokens.pop();
    tokens.push(TokenTree::Group(Group::new(
        Delimiter::Brace,
        members.into_iter().collect(),
    )));
    Ok(tokens.into_iter().collect())
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
