fn main() {
    cc::Build::new()
        .file("src/emitter/llvm.cpp")
        .cpp(true)
        .compile("llvm_emitter");
    println!("cargo::rerun-if-changed=src/emitter/llvm.cpp");
    println!("cargo:rustc-link-lib=dylib=LLVMCore");
    // /usr/lib is local installation location and /home/runner/work/bcomp/bcomp/llvm is buildbot
    println!("cargo:rustc-link-search=native=/usr/lib/llvm-18/lib:/home/runner/work/bcomp/bcomp/llvm/lib");
}
