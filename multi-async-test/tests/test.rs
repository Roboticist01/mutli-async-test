use multi_async_test::multi_test;
async fn get_true() -> bool {
    true
}

#[multi_test]
async fn executor() {
    assert_eq!(get_true().await, true);
}