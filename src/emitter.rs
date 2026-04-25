//! The emitter for turning the abstract syntax tree into Cranelift IR.

use cranelift_codegen::{isa, settings};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::default_libcall_names;
use cranelift_object::{ObjectBuilder, ObjectModule};
use target_lexicon::HOST;

/// The emitter state.
#[allow(dead_code)]
pub struct Emitter {
    module: ObjectModule,
    function_context: FunctionBuilderContext,
}

#[allow(unused_variables, dead_code)]
impl Emitter {
    pub fn new() -> anyhow::Result<Self> {
        let shared_flags = settings::Flags::new(settings::builder());
        let isa_builder = isa::lookup(HOST)?;
        let isa = isa_builder.finish(shared_flags)?;
        let builder = ObjectBuilder::new(isa, "bcomp", default_libcall_names())?;

        Ok(Self {
            module: ObjectModule::new(builder),
            function_context: FunctionBuilderContext::new(),
        })
    }
}
