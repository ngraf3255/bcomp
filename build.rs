fn main() {
    cc::Build::new()
        .file("src/emitter/llvm_bindings.cpp")
        .cpp(true)
        .compile("llvm_emitter");
    println!("cargo::rerun-if-changed=src/emitter/llvm_bindings.c");
    println!("cargo:rustc-link-lib=dylib=LLVMCore");
    println!("cargo:rustc-link-search=native=/usr/lib/llvm-18/lib"); // adjust path as needed
}
