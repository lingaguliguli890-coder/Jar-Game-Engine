use cc::Build;
use std::env;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    // Compile C script runtime
    Build::new()
        .file("src/c_runtime/script_engine.c")
        .file("src/c_runtime/script_loader.c")
        .include("src/c_runtime/include")
        .compile("jar_c_runtime");
    
    // Link libraries
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=jar_c_runtime");
    println!("cargo:rustc-link-lib=dylib=c");
}
