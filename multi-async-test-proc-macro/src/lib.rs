extern crate proc_macro;
use proc_macro2::TokenStream;

use quote::quote;
use syn::{parse_macro_input, ItemFn};



#[proc_macro_attribute]
pub fn multi_test_async(_args: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as ItemFn);
    assert!(input.sig.asyncness.is_some(), "Can only test aync functions on async executors!");

    let smol = get_smol(input.clone());
    let tokio = get_tokio(input);

    quote! {
        #smol
        #tokio
    }.into()
}

fn get_smol(mut func: ItemFn) -> TokenStream {
    let orig_ident = func.sig.ident;
    func.sig.ident = syn::Ident::new(&format!("{}_smol", &*orig_ident.to_string()), orig_ident.span());
    quote! {
        #[::multi_async_test::macro_rules_apply(::multi_async_test::smol_test)]
        #func
    }
}

fn get_tokio(mut func: ItemFn) -> TokenStream {
    let orig_ident = func.sig.ident;
    func.sig.ident = syn::Ident::new(&format!("{}_smol", &*orig_ident.to_string()), orig_ident.span());
    quote! {
        #[::multi_async_test::__private::tokio_test]
        #func
    }
}
