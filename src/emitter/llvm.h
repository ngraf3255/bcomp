// emitter/llvm.h
// Template header for LLVM emitter

#ifndef EMITTER_LLVM_H
#define EMITTER_LLVM_H

extern "C" {
    // int return cooresponds to an error code

    /// @brief Initializes the llvm tools, such as the builder
    /// @return error code representing request status
    int init_llvm();

    int generate_expr();

    int generate_num();

    int generate_variable();

    int generate_binary_op();

    int generate_function_call();

    int generate_function_prototype();

    int generate_function_definition();

    int shutdown_llvm();

}

#endif // EMITTER_LLVM_H