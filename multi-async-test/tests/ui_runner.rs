use ui_test::{
    default_file_filter, default_per_file_config, dependencies::DependencyBuilder, run_tests_generic,
    status_emitter::StatusEmitter, Args, Config, Format,
};

/// Creates a config running the tests in `tests/ui/{dir}` with the given features of `ui-deps` enabled
fn config(dir: &str, features: &[&str], args: &Args) -> Config {
    let mut config = Config::rustc(format!("tests/ui/{dir}"));
    config.out_dir.push(dir);

    let mut deps = DependencyBuilder {
        // A separate crate is used since ui_test fails on disabled optional dependencies
        crate_manifest_path: "tests/ui-deps/Cargo.toml".into(),
        ..DependencyBuilder::default()
    };
    if !features.is_empty() {
        deps.program.args.push("--features".into());
        deps.program.args.push(features.join(",").into());
    }
    config.comment_defaults.base().set_custom("dependencies", deps);

    // Keep error output stable regardless of the environment and proc-macro source layout
    for var in ["RUST_BACKTRACE", "RUST_LIB_BACKTRACE"] {
        config.program.envs.push((var.into(), Some("0".into())));
    }
    config.stderr_filter(r"Multi-async-test-error at /^(.*?)\: /", "$LOCATION");

    config.with_args(args);
    config
}

fn main() -> ui_test::color_eyre::Result<()> {
    let args = Args::test()?;

    let configs = vec![
        config("no_features", &[], &args),
        config("pollster_only", &["pollster"], &args),
        config("all_features", &["all"], &args),
    ];

    let abort_checks: Vec<_> = configs.iter().map(|config| config.abort_check.clone()).collect();
    ctrlc::set_handler(move || abort_checks.iter().for_each(|check| check.abort()))?;

    if let Format::Pretty = args.format {
        println!("Compiler: {}", configs[0].program.display());
    }
    let emitter: Box<dyn StatusEmitter> = args.format.into();

    // Compile all `.rs` files in each config's directory (relative to your
    // Cargo.toml) and compare their output against the corresponding
    // `.stderr` files.
    run_tests_generic(configs, default_file_filter, default_per_file_config, emitter)
}
