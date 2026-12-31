use multi_async_test::multi_test;

#[multi_test(executors = ("tokio","pollster"), executors = ("smol"))] //~ error: executors must not be specified more than once
async fn test() {
    panic!("Shouldn't compile")
}
