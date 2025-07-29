#include "llvm/ADT/APFloat.h"
#include "llvm/ADT/STLExtras.h"
#include "llvm/IR/BasicBlock.h"
#include "llvm/IR/Constants.h"
#include "llvm/IR/DerivedTypes.h"
#include "llvm/IR/Function.h"
#include "llvm/IR/IRBuilder.h"
#include "llvm/IR/LLVMContext.h"
#include "llvm/IR/Module.h"
#include "llvm/IR/Type.h"
#include "llvm/IR/Verifier.h"

#include "llvm.h"

static std::unique_ptr<llvm::LLVMContext> Context;
static std::unique_ptr<llvm::Module> Module;
static std::unique_ptr<llvm::IRBuilder<>> Builder;
static std::unordered_map<std::string, llvm::Value *> NamedValues;

//** Initializes the needed LLVM modules */
int init_llvm() {

    Context = std::make_unique<llvm::LLVMContext>();
    Module = std::make_unique<llvm::Module>("bcomp module tool", *Context);

    // Creates builder for the module
    Builder = std::make_unique<llvm::IRBuilder<>>(*Context);

    // Add logic to verify context, module, and builder creation went well
    return 0;
}

int generate_num(double value) {
    // this is fucked
    // I need to spend some more time thinking about how to architect
    // what does the IR generation, and how I want to pass things accross ffi
    // return (int) (llvm::ConstantFP::get(*Context, llvm::APFloat(value)));
    return 0;
}

int generate_expr() {

}


int shutdown_llvm() {

    // Displays the generated llvm
    // we shouldn't have to worry about deleting 
    // unique_ptrs since they will automatically 
    // delete at the end of program execution
    Module->print(llvm::errs(), nullptr);
}

