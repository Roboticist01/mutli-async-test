//@rustc-env: CARGO_MANIFEST_DIR=tests/ui/manifests/empty_executors
use multi_async_test::multi_test;

#[multi_test] //~ ERROR: custom attribute panicked
async fn test() {}

fn main() {}
