use multi_async_test::multi_test;
async fn get_true() -> bool {
    true
}

#[multi_test]
async fn executor() {
    assert_eq!(get_true().await, true);
}

#[multi_test(executors = ("tokio", "smol"))]
async fn attribute_configured() {
    assert_eq!(get_true().await, true);
}

#[cfg(false)]
#[multi_test]
async fn never_executes() {
    assert_eq!(get_true().await, false);
}

#[cfg(true)]
#[multi_test]
async fn cfg_true_top() {
    assert!(get_true().await);
}

#[multi_test]
#[cfg(true)]
async fn cfg_true_bottom() {
    assert!(get_true().await);
}

#[multi_test]
#[ignore = "Ignore Test"]
async fn ignored_bottom() {
    assert!(false, "This test ought be ignored")
}

#[ignore = "Ignore Test"]
#[multi_test]
async fn ignored_top() {
    assert!(false, "This test ought be ignored")
}