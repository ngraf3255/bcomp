//! The emitter for turning the abstract syntax tree into Cranelift IR.

use cranelift::prelude::*;
use cranelift_codegen::{Context, isa, settings};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use target_lexicon::HOST;

use crate::parser::{
    ast::{Program, Statement},
    expression::{BinaryOperator, Expression, LiteralExpression},
};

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
    context: Context,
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
            context: Context::new(),
        })
    }

    pub fn emit_program(mut self, program: &Program) -> anyhow::Result<Vec<u8>> {
        let main_func_id = {
            let sig = main_signature(self.module.isa());

            // Add this function to our Module.
            self.module
                .declare_function("_start", Linkage::Export, &sig)?
        };
        // These contain the context needed for generating code for a function.
        //
        // It's a lot more efficient to construct them once, and then re-use them for all functions.

        let mut builder = FunctionBuilder::new(&mut self.context.func, &mut self.function_context);
        builder.func.signature = main_signature(self.module.isa());

        // Create the functions entry block.
        let block0 = builder.create_block();
        builder.switch_to_block(block0);

        // When we know that there are no more blocks to be written which may jump to this block, we want to seal
        // it. This improves the quality of code generation.
        builder.seal_block(block0);

        for line in &program.lines {
            for statement in &line.statements {
                Self::emit_statement(&mut builder, statement);
            }
        }

        // returns 0 as a good return value for our program
        let zero = builder.ins().iconst(types::I32, 0);
        builder.ins().return_(&[zero]);

        if let Err(err) = codegen::verify_function(builder.func, self.module.isa()) {
            panic!("verifier error: {err}");
        }

        builder.finalize();

        self.module
            .define_function(main_func_id, &mut self.context)?;

        self.context.clear();

        // Finalize the module to generate our `Product`.
        //
        // If we have additional information such as unwind information or DWARF debug information,
        // they can be added to `Product`. For this example, we'll skip such optional additions.
        let product = self.module.finish();

        // Generate the object file.
        let bytes = product.emit()?;
        Ok(bytes)
    }

    fn emit_statement(builder: &mut FunctionBuilder, stmt: &Statement) {
        match stmt {
            // emits return logic if we hit something like this
            Statement::End | Statement::Return => {
                let zero = builder.ins().iconst(types::I32, 0);
                builder.ins().return_(&[zero]);
            }
            Statement::Expression(expr) => {
                Self::emit_expression_inner(builder, expr);
            }
            _ => todo!(),
        }
    }

    fn emit_expression_inner(builder: &mut FunctionBuilder, expr: &Expression) -> Value {
        match expr {
            Expression::Literal(literal) => Self::emit_literal(builder, literal),
            Expression::Binary(binary) => {
                let left = Self::emit_expression_inner(builder, binary.left());
                let right = Self::emit_expression_inner(builder, binary.right());

                match binary.operator() {
                    BinaryOperator::Plus => builder.ins().iadd(left, right),
                    BinaryOperator::Minus => builder.ins().isub(left, right),
                    BinaryOperator::Multiply => builder.ins().imul(left, right),
                    BinaryOperator::Divide => builder.ins().sdiv(left, right),
                    BinaryOperator::Equal => builder.ins().icmp(IntCC::Equal, left, right),
                    BinaryOperator::Less => builder.ins().icmp(IntCC::SignedLessThan, left, right),
                    BinaryOperator::Greater => {
                        builder.ins().icmp(IntCC::SignedGreaterThan, left, right)
                    }
                    BinaryOperator::LessEqual => {
                        builder
                            .ins()
                            .icmp(IntCC::SignedLessThanOrEqual, left, right)
                    }
                    BinaryOperator::GreaterEqual => {
                        builder
                            .ins()
                            .icmp(IntCC::SignedGreaterThanOrEqual, left, right)
                    }
                    BinaryOperator::NotEqual => builder.ins().icmp(IntCC::NotEqual, left, right),
                }
            }
            Expression::Grouping(grouping) => {
                Self::emit_expression_inner(builder, grouping.expression())
            }
            Expression::Identifier(identifier) => {
                panic!(
                    "identifier expressions are not supported yet: {}",
                    identifier.name()
                )
            }
        }
    }

    fn emit_literal(builder: &mut FunctionBuilder, literal: &LiteralExpression) -> Value {
        match literal {
            LiteralExpression::Integer(value) => builder.ins().iconst(types::I32, *value),
            LiteralExpression::Char(value) => {
                builder.ins().iconst(types::I32, i64::from(*value as u32))
            }
            LiteralExpression::Float(_) | LiteralExpression::String(_) => {
                panic!("only integer and char literals are supported by the emitter")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use cranelift::prelude::*;
    use cranelift_module::Module;

    use crate::{
        emitter::{Emitter, main_signature},
        parser::expression::{BinaryOperator, Expression},
    };

    fn emit_expression_ir(expr: &Expression) -> anyhow::Result<String> {
        let mut context = cranelift_codegen::Context::new();
        let mut function_context = cranelift_frontend::FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut context.func, &mut function_context);
        builder.func.signature = main_signature(Emitter::new()?.module.isa());

        let block = builder.create_block();
        builder.switch_to_block(block);
        builder.seal_block(block);

        let value = Emitter::emit_expression_inner(&mut builder, expr);
        builder.ins().return_(&[value]);
        builder.finalize();

        Ok(context.func.to_string())
    }

    #[test]
    fn emit_integer_expression() -> anyhow::Result<()> {
        let ir = emit_expression_ir(&Expression::integer(42))?;

        assert!(ir.contains("iconst.i32 42"));
        assert!(ir.contains("return v0"));

        Ok(())
    }

    #[test]
    fn emit_char_expression() -> anyhow::Result<()> {
        let ir = emit_expression_ir(&Expression::char('A'))?;

        assert!(ir.contains("iconst.i32 65"));

        Ok(())
    }

    #[test]
    fn emit_add_expression() -> anyhow::Result<()> {
        let ir = emit_expression_ir(&Expression::binary(
            Expression::integer(1),
            BinaryOperator::Plus,
            Expression::integer(2),
        ))?;

        assert!(ir.contains("iadd"));

        Ok(())
    }

    #[test]
    fn emit_multiply_expression() -> anyhow::Result<()> {
        let ir = emit_expression_ir(&Expression::binary(
            Expression::integer(3),
            BinaryOperator::Multiply,
            Expression::integer(4),
        ))?;

        assert!(ir.contains("imul"));

        Ok(())
    }

    #[test]
    fn emit_grouping_expression() -> anyhow::Result<()> {
        let ir = emit_expression_ir(&Expression::grouping(Expression::integer(7)))?;

        assert!(ir.contains("iconst.i32 7"));

        Ok(())
    }
}
