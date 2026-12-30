use ui_test::{run_tests, Config, dependencies::DependencyBuilder};

fn main() -> ui_test::color_eyre::Result<()> {
    let mut config = Config::rustc("tests/ui");

    config.comment_defaults.base().set_custom("dependencies", DependencyBuilder {
        // A separate crate is used since ui_test fails on disabled optional dependencies
        crate_manifest_path: "tests/ui-deps/Cargo.toml".into(),
        ..DependencyBuilder::default()
    });

    // Keep error output stable regardless of the environment and proc-macro source layout
    for var in ["RUST_BACKTRACE", "RUST_LIB_BACKTRACE"] {
        config.program.envs.push((var.into(), Some("0".into())));
    }
    config.stderr_filter(r"loc: Location \{[^}]*\}", "loc: $$LOCATION");

    let abort_check = config.abort_check.clone();
    ctrlc::set_handler(move || abort_check.abort())?;

    // Compile all `.rs` files in the given directory (relative to your
    // Cargo.toml) and compare their output against the corresponding
    // `.stderr` files.
    run_tests(config)
}