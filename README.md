# Multi Async Test
Multi Async Test allows use to automatically test your async function across several different async runtimes. Currently, `smol`, `tokio`, and `pollster` are supported.
## Usage:
First, enable the crate features corresponding to the runtimes you would like to use (note that none are enabled by default)

Then, a test setup like:
```rust 
use multi_async_test::multi_test;
async fn get_true() -> bool {
    true
}

#[multi_test]
async fn executor() {
    assert_eq!(get_true().await, true);
}

#[multi_test(executors = ("tokio",))]
async fn only_on_tokio() {
    assert_eq!(get_true().await, true);  
}
```

Will result in output like:
```shell
Running tests/test.rs

running 3 tests
test executor_pollster ... ok
test executor_smol ... ok
test executor_tokio ... ok
test only_on_tokio_tokio ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Note that this crate depends on every runtime you enable, so be sure to put it under `[dev-dependencies]` to avoid excess runtime dependencies

### Configuring:
By default, all features enabled as Cargo features will be executed. However, this can cause problems if feature unification causes crates with different features enabled to unify the features and enable undesired features. To get around this, you may specify an `executors` array in `[package.metadata.multi-async-test]` containing the string names of the executors you would like to run. The names are the same as the Cargo features

If you need to control executors on individual functions, specify the executors argument, which must be a parenthesis-enclosed comma-delimited list of executors.
Only executors specified in `Cargo.toml` may be used if `[package.metadata.multi-async-test]` is set, otherwise any executor configured in may be used