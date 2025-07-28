//! The emitter for turning the abstract syntax tree into LLVM IR

// Temp used for the emitter placeholder
use crate::parser;
use std::marker::PhantomData;

#[link(name = "llvm_emitter", kind = "static")]
unsafe extern "C" {
    fn init_llvm() -> isize;
}

/// The emiter structure, including a lifetime.
///
/// See lexer.rs about doing away with lifetimes like this
#[allow(dead_code)]
pub struct Emitter<'ctx> {
    temporary: PhantomData<&'ctx ()>,
}

#[allow(unused_variables, dead_code)]
impl<'ctx> Emitter<'ctx> {
    pub fn new(module_name: &str) -> Self {
        unsafe { init_llvm() };

        unimplemented!()
    }

    // Entry point for emitting LLVM IR from the AST
    pub fn emit(&mut self, ast: &parser::AstNode) {
        unimplemented!();
    }

    /// Used to emit single statements
    fn emit_statement(&mut self, stmt: &parser::AstNode) {
        unimplemented!();
    }

    /// Emit code to print to the console
    fn emit_print(&mut self, expr: &parser::AstNode) {
        unimplemented!();
    }

    /// Emit some mathmatical expression
    fn emit_expression(&mut self, expr: &parser::AstNode) {
        unimplemented!();
    }
}

#[cfg(test)]
mod test {
    use ntest::timeout;

    use crate::emitter::init_llvm;

    #[test]
    #[timeout(100)]
    fn test_llvm_init() {
        unsafe { init_llvm() };
    }
}
