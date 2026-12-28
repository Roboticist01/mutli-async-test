//! Internal macro implementations for multi-async-test
#![warn(missing_docs)]

extern crate proc_macro;
use proc_macro2::TokenStream;

use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// Run the annotated async function across each executor enabled in the crate features
/// # Example:
/// ```
/// # extern crate multi_async_test;
/// use multi_async_test::multi_test;
/// async fn get_true() -> bool {
///     true
/// }
///
/// #[multi_test]
/// async fn executor() {
///     assert_eq!(get_true().await, true);
/// }
/// ```
#[proc_macro_attribute]
pub fn multi_test(_args: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as ItemFn);
    assert!(input.sig.asyncness.is_some(), "Can only test aync functions on async executors!");

    let executors: &[&dyn Fn(ItemFn) -> TokenStream] = &[
        #[cfg(feature = "tokio")]
        &get_tokio,
        #[cfg(feature = "smol")]
        &get_smol,
        #[cfg(feature = "pollster")]
        &get_pollster
    ];

    assert!(executors.len() != 0, "You have tried to test with every executor disabled. Perhaps you forgot to enable some?");

    let mut funcs = Vec::with_capacity(executors.len());
    for executor in executors.into_iter() {
        funcs.push(executor(input.clone()));
    }

    quote! {
        #(#funcs)
        *
    }.into()
}

#[allow(unused, reason="This function is unused when all executors are disabled")]
fn add_suffix(func: &mut ItemFn, suffix: &str) {
    let orig_ident = &func.sig.ident;
    func.sig.ident = syn::Ident::new(&format!("{}_{}", &*orig_ident.to_string(), suffix), orig_ident.span());
}

#[cfg(feature = "smol")]
fn get_smol(mut func: ItemFn) -> TokenStream {
    add_suffix(&mut func, "smol");
    quote! {
        #[::multi_async_test::__private::macro_rules_apply(::multi_async_test::__private::smol_test)]
        #func
    }
}

#[cfg(feature = "tokio")]
fn get_tokio(mut func: ItemFn) -> TokenStream {
    add_suffix(&mut func, "tokio");
    quote! {
        #[::multi_async_test::__private::tokio_test]
        #func
    }
}

#[cfg(feature = "pollster")]
fn get_pollster(mut func: ItemFn) -> TokenStream {
    add_suffix(&mut func, "pollster");
    quote! {
        #[::multi_async_test::__private::pollster::test(crate = ::multi_async_test::__private::pollster)]
        #func
    }
}
