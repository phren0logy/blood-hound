// On macOS the prebuilt ONNX Runtime needs one function from clang's own
// support library, which Rust does not link. Ask clang where it is, because the
// path changes with each compiler version.
use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let output = Command::new("clang").arg("--print-resource-dir").output();
    let output = output.expect("clang is required to build on macOS");
    assert!(output.status.success(), "clang --print-resource-dir failed");
    let dir = String::from_utf8(output.stdout).expect("clang printed a path that is not UTF-8");
    let library = format!("{}/lib/darwin/libclang_rt.osx.a", dir.trim());
    // Look again if a compiler update moves or replaces it.
    println!("cargo:rerun-if-changed={library}");
    println!("cargo:rustc-link-arg-bins={library}");
}
