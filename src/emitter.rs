//! The emitter for turning the abstract syntax tree into LLVM IR

// Temp used for the emitter placeholder
use crate::parser;
use std::marker::PhantomData;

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
        unimplemented!()
    }

}
