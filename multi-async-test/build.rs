fn main() {
    println!("cargo::rerun-if-changed=README.md");
    println!("cargo::rerun-if-changed=../README.md");

    let out_dir = std::env::var_os("OUT_DIR").unwrap();
    let dest = std::path::Path::new(&out_dir).join("README.md");

    if std::path::Path::new("README.md").exists() {
        // Used during `cargo publish` verification & crates.io/docs.rs builds
        std::fs::copy("README.md", dest).unwrap();
    } else {
        // Used during local `cargo doc`, `cargo check`, and `cargo test`
        std::fs::copy("../README.md", dest).unwrap();
    }
}