//@rustc-env: CARGO_MANIFEST_DIR=tests/ui/manifests/executor_not_enabled
use multi_async_test::multi_test;

#[multi_test] //~ ERROR: custom attribute panicked
async fn test() {}

fn main() {}
