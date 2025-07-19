// build.rs

fn main() {
    cc::Build::new()
        .file("src/emitter/llvm_bindings.c")
        .compile("llvm_emitter");
    println!("cargo::rerun-if-changed=src/emitter/llvm_bindings.c");
}
