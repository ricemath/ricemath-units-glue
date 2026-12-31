//! Names the shared library so that a program finds it where it is installed, not in the build folder.
use std::env;

fn main() {
    // Given a Linux build, when the library is linked, then it has the SONAME lib<name>.so;
    // given a macOS build, then its install name is @rpath/lib<name>.dylib.
    let name = env::var("CARGO_PKG_NAME")
        .unwrap_or_default()
        .replace('-', "_");
    match env::var("CARGO_CFG_TARGET_OS").unwrap_or_default().as_str() {
        "macos" => println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/lib{name}.dylib"),
        "linux" => println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,lib{name}.so"),
        _ => {}
    }
    // The tests compare the host with the target: cargo gives both to the build script only.
    if let Ok(host) = env::var("HOST") {
        println!("cargo:rustc-env=RM_BUILD_HOST={host}");
    }
    if let Ok(target) = env::var("TARGET") {
        println!("cargo:rustc-env=RM_BUILD_TARGET={target}");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
