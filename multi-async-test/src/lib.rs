pub use multi_async_test_proc_macro::*;
pub mod __private {
    pub use smol_macros::test as smol_test;
    pub use macro_rules_attribute::apply as macro_rules_apply;
    pub use tokio::test as tokio_test;
}