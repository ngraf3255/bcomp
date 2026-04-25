//! The emitter for turning the abstract syntax tree into Cranelift IR.

use std::{fs::File, io::Write};

use cranelift::prelude::*;
use cranelift_codegen::{isa, settings};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use target_lexicon::HOST;

use crate::parser::ast::Program;

fn main_signature(isa: &dyn isa::TargetIsa) -> Signature {
    // The `CallConv` defines how primitives in parameters and return values are handled.
    // Mainly which registers are used and when stack spills are used.
    //
    // In general, it's best to use `CallConv::Fast`.
    //
    // However, since the function we define is invoked from our targeted OS, we need to use
    // the calling convention the OS expects.
    let call_conv = isa.default_call_conv();

    Signature {
        call_conv,
        params: vec![],
        // Since we're linking to libc, we can return the exit code from main.
        returns: vec![AbiParam::new(types::I32)],
    }
}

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

    pub fn emit_program(mut self, program: &Program) -> anyhow::Result<Vec<u8>> {
        let main_func_id = {
            let sig = main_signature(self.module.isa());

            // Add this function to our Module.
            self.module
                .declare_function("main", Linkage::Export, &sig)?
        };
        // These contain the context needed for generating code for a function.
        //
        // It's a lot more efficient to construct them once, and then re-use them for all functions.
        let mut ctx = codegen::Context::new();

        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut self.function_context);
        builder.func.signature = main_signature(self.module.isa());

        // Create the functions entry block.
        let block0 = builder.create_block();
        builder.switch_to_block(block0);

        // When we know that there are no more blocks to be written which may jump to this block, we want to seal
        // it. This improves the quality of code generation.
        builder.seal_block(block0);

        let one = builder.ins().iconst(types::I32, 1);
        let two = builder.ins().iadd(one, one);

        // Use the result of the addition as an exit code
        builder.ins().return_(&[two]);

        if let Err(err) = codegen::verify_function(builder.func, self.module.isa()) {
            panic!("verifier error: {err}");
        }

        builder.finalize();

        println!("fn main:\n{}", &ctx.func);

        self.module.define_function(main_func_id, &mut ctx)?;

        ctx.clear();

        // Finalize the module to generate our `Product`.
        //
        // If we have additional information such as unwind information or DWARF debug information,
        // they can be added to `Product`. For this example, we'll skip such optional additions.
        let product = self.module.finish();

        // Generate the object file.

        let bytes = product.emit()?;

        let fname = "output-a-binary.o";
        let mut f = File::create(fname)?;
        f.write_all(&bytes)?;

        println!(" wrote output to {fname}");

        Ok(bytes)
    }
}
