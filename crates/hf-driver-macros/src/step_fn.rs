//! A step is a plain function that takes only what it needs, and can be called directly. This
//! adds next to it a module of the same name with `op`, the one shape the registry calls:
//! `fn(target: Option<&str>, args: Value, ctx: Option<&C>) -> OpResult`. `op_read!` and `op_act!`
//! register `name::op`.
//!
//! In the function written by the author:
//! - `#[ctx] ctx: &C` is the run context. Without it the step takes none. A step called without
//!   a context fails with `NoContext`.
//! - `#[target] id: T` is the target, parsed from its text (`T: FromStr`); `Option<T>` makes it
//!   optional. Without it the step ignores the target.
//! - every other parameter is an argument, read from the JSON object by its own name; an
//!   `Option<_>` one may be missing.
//!
//! The author's function stays as written, without the markers.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse2, Error, FnArg, Ident, ItemFn, Pat, PatType, Result, Type};

/// A marker on a parameter, removed before the function is written back.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Ctx,
    Target,
    Arg,
}

fn role(param: &mut PatType) -> Role {
    let mut role = Role::Arg;
    param.attrs.retain(|a| {
        if a.path().is_ident("ctx") {
            role = Role::Ctx;
            false
        } else if a.path().is_ident("target") {
            role = Role::Target;
            false
        } else {
            true
        }
    });
    role
}

fn name(param: &PatType) -> Result<Ident> {
    match &*param.pat {
        Pat::Ident(p) => Ok(p.ident.clone()),
        other => Err(Error::new_spanned(
            other,
            "a step parameter must be a plain name",
        )),
    }
}

/// `Some(T)` for `Option<T>`.
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let last = path.path.segments.last()?;
    if last.ident != "Option" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    match args.args.first()? {
        syn::GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

pub fn wrap(item: TokenStream) -> Result<TokenStream> {
    let mut func: ItemFn = parse2(item)?;
    if !func.sig.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &func.sig.generics,
            "a step cannot be generic",
        ));
    }
    let mut ctx: Option<(Ident, Type)> = None;
    let mut target: Option<(Ident, Type)> = None;
    let mut arguments: Vec<(Ident, Type)> = Vec::new();
    let mut call = Vec::new();
    for input in &mut func.sig.inputs {
        let FnArg::Typed(param) = input else {
            return Err(Error::new_spanned(
                input,
                "a step is a function, not a method",
            ));
        };
        let role = role(param);
        let id = name(param)?;
        let ty = (*param.ty).clone();
        call.push(id.clone());
        match role {
            Role::Ctx => {
                let Type::Reference(r) = &ty else {
                    return Err(Error::new_spanned(&ty, "the context is taken by reference"));
                };
                ctx = Some((id, (*r.elem).clone()));
            }
            Role::Target => target = Some((id, ty)),
            Role::Arg => arguments.push((id, ty)),
        }
    }

    let outer = func.sig.ident.clone();
    let vis = func.vis.clone();

    let ctx_param = ctx.as_ref().map(|(_, ty)| quote! { , __ctx: Option<&#ty> });
    let ctx_stmt = ctx.as_ref().map(|(id, _)| {
        quote! { let #id = __ctx.ok_or(::hf_driver::OpError::NoContext)?; }
    });
    let target_stmt = target.as_ref().map(|(id, ty)| match option_inner(ty) {
        Some(inner) => quote! {
            let #id: #ty = __target
                .map(str::parse::<#inner>)
                .transpose()
                .map_err(|e| ::hf_driver::OpError::BadTarget(e.to_string()))?;
        },
        None => quote! { let #id: #ty = ::hf_driver::require_target(__target)?; },
    });
    let args_stmt = if arguments.is_empty() {
        None
    } else {
        let names: Vec<_> = arguments.iter().map(|(n, _)| n).collect();
        let types: Vec<_> = arguments.iter().map(|(_, t)| t).collect();
        Some(quote! {
            #[derive(::hf_driver::serde::Deserialize)]
            #[serde(crate = "::hf_driver::serde")]
            struct __StepArgs { #( #names: #types, )* }
            let __StepArgs { #( #names, )* } = ::hf_driver::parse_args(__args)?;
        })
    };

    Ok(quote! {
        #func
        #[doc(hidden)]
        #vis mod #outer {
            #[allow(unused_imports)]
            use super::*;
            pub fn op(
                __target: Option<&str>,
                __args: ::hf_driver::serde_json::Value
                #ctx_param
            ) -> ::hf_driver::OpResult {
                #ctx_stmt
                #target_stmt
                #args_stmt
                super::#outer( #( #call ),* )
            }
        }
    })
}
