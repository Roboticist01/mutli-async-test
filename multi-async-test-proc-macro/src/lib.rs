//! Internal macro implementations for multi-async-test
#![warn(missing_docs)]

extern crate proc_macro;

use std::backtrace::Backtrace;
use std::fmt::{write, Formatter, Debug};
use std::fmt::Display;
use proc_macro2::TokenStream;

use quote::quote;
use syn::{parse_macro_input, ItemFn};
use std::path::PathBuf;

const POTENTIAL_EXECUTORS: &[(&str, &dyn Fn(ItemFn) -> TokenStream)] = &[
    #[cfg(feature = "tokio")]
    ("tokio", &get_tokio),
    #[cfg(feature = "smol")]
    ("smol", &get_smol),
    #[cfg(feature = "pollster")]
    ("pollster",&get_pollster)
];

/// Run the annotated async function across each executor enabled in the crate features
/// # Configuring:
/// Cargo features can be used to select which executors are enabaled and compiled. By default,
/// all executors configured in with Cargo will run. If it is desired to no run all configured
/// executors, the `[package.metadata.multi-async-test]` in `Cargo.toml` may be set to an array of strings
/// representing the desired executors, with the same name as the cargo features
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
    #[cfg(not(any(feature = "tokio", feature = "smol", feature = "pollster")))]
    panic!("Every runtime was configured out! Please enable the features for some.");
    
    let input = parse_macro_input!(input as ItemFn);
    assert!(input.sig.asyncness.is_some(), "Can only test async functions on async executors!");

    let mut executors = Vec::with_capacity(POTENTIAL_EXECUTORS.len());

    if let Some(configured_executors) = get_executors().expect("Failed to parse executors!") {
        'config: for configured in configured_executors {
            for candidate in POTENTIAL_EXECUTORS.iter() {
                if configured == candidate.0 {
                    executors.push(candidate.1);
                    continue 'config;
                }
            }
            panic!("Executor {} does not exist! Did you spell it correctly?", configured)
        }
    }
    else {
        executors.extend(POTENTIAL_EXECUTORS.iter().map(|(_name, executor)| {executor}))
    }


    assert!(!executors.is_empty(), "You have tried to test with every executor disabled. Perhaps you forgot to enable some after creating [package.metadata.multi-async-test.executors]?");

    let mut funcs = Vec::with_capacity(executors.len());
    for executor in executors.iter() {
        funcs.push(executor(input.clone()));
    }

    let manifest_path_buf = get_manifest().expect("Failed to get manifest");
    let manifest_path = manifest_path_buf.to_str().expect("Path to manifest must be UTF-8!");

    quote! {
        const _: &'static str = include_str!(#manifest_path);

        #(#funcs)
        *
    }.into()
}

struct Error{
    msg: String,
    backtrace: Backtrace,
}

impl Error {
    pub fn from_msg(msg: String) -> Self {
        let backtrace = std::backtrace::Backtrace::capture();
        Self { msg, backtrace, }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        write(f, format_args!("Multi-async-test-error: {} Backtrace:\n{}", self.msg, self.backtrace))
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        <Self as Display>::fmt(self, f) //We need this for expect to use our nice printing impl above
    }
}

impl<T> From<T> for Error where T: std::error::Error {
    fn from(source: T) -> Self {
        Self::from_msg(source.to_string())
    }
}


fn get_manifest() -> Result<PathBuf, Error> {
    Ok(PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("Cargo.toml"))
}

fn get_executors() -> Result<Option<Vec<String>>, Error> {
    let manifest_path = get_manifest()?;
    let content = std::fs::read_to_string(&manifest_path).expect("Failed to read Cargo.toml");
    let parsed: toml::Table = toml::from_str(&content).expect("Cargo.toml must parse for Cargo to run proc-macros");
    if let Some(package) = parsed.get("package")
        && let Some(metadata) = package.get("metadata")
        && let Some(pkg) = metadata.get("multi-async-test")
        && let Some(executors) = pkg.get("executors")
    {
        let array = executors.as_array().ok_or_else(||{Error::from_msg("Failed to parse executors as a list!".to_string())})?;
        let mut res = Vec::with_capacity(array.len());
        for value in array {
            res.push(value.as_str().ok_or_else(|| {Error::from_msg(format!("Failed to parse executor `{}` as a string",value))})?.to_string());
        }
        Ok(Some(res))
    }
    else {
        Ok(None)
    }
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
