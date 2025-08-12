use std::process::Command;
use std::str;

fn main() {
    let include = String::from_utf8(
        Command::new("llvm-config-19")
            .arg("--includedir")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();

    let libdir = str::from_utf8(
        &Command::new("llvm-config-19")
            .arg("--libdir")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();

    cc::Build::new()
        .file("src/emitter/llvm.cpp")
        .cpp(true)
        .include(&include)
        .flag("-Wno-unused-parameter")
        .flag("-Wno-unused-local-typedefs")
        .flag("-Wno-sign-compare")
        .flag("-Wno-missing-field-initializers")
        .flag("-Wno-cast-function-type")
        .flag("-Wno-unknown-pragmas")
        .compile("llvm_emitter");
    
    println!("cargo:rerun-if-changed=src/emitter/llvm.cpp");
    println!("cargo:rustc-link-lib=dylib=LLVMCore");
    println!("cargo:rustc-link-search=native={libdir}");
}
