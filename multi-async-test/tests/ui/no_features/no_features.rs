use multi_async_test::multi_test;

#[multi_test] //~ ERROR: custom attribute panicked
async fn test() {}

fn main() {}
