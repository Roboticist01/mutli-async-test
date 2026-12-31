use multi_async_test::multi_test;

#[multi_test(executors = ("tokio", "doesn't exist"))] //~ error: Unknown executor: 'doesn't exist'
async fn test() {
    panic!("Shouldn't compile")
}