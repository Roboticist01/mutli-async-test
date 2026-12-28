#![warn(missing_docs)]
#![doc = include_str!(concat!(env!("OUT_DIR"), "/README.md"))]

pub use multi_async_test_proc_macro::*;

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "smol")]
    pub use smol_macros::test as smol_test;
    #[cfg(feature = "smol")]
    pub use macro_rules_attribute::apply as macro_rules_apply;
    #[cfg(feature = "tokio")]
    pub use tokio::test as tokio_test;
    #[cfg(feature = "pollster")]
    pub use pollster::test as pollster_test;
}
