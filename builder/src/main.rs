use std::{fs, path::Path, process::Command};
fn run(cmd: &str, args: &[&str]) {
    assert!(
        Command::new(cmd).args(args).status().expect(cmd).success(),
        "{cmd} failed"
    );
}
fn main() {
    std::env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
    run(
        "cargo",
        &[
            "build",
            "--locked",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--manifest-path",
            "src/Cargo.toml",
        ],
    );
    fs::create_dir_all("dist").unwrap();
    run(
        "wasm-bindgen",
        &[
            "--target",
            "web",
            "--out-dir",
            "dist",
            "--no-typescript",
            "src/target/wasm32-unknown-unknown/release/saut_ui.wasm",
        ],
    );
    for name in ["index.html", "saut.css", "mark.svg"] {
        fs::copy(format!("src/{name}"), format!("dist/{name}")).unwrap();
    }
    // Bootstrap the generated Rust bindings without any inline script permissions.
    fs::write(
        "dist/start.js",
        "import init from './saut_ui.js'; await init();",
    )
    .unwrap();
}
