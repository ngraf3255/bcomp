#![allow(dead_code)]
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::values::{BasicValue, FloatValue, GlobalValue};

#[derive(Debug)]
enum Expr {
    // First linked node is left side
    // Second linked node is right
    Binary { operator: char },

    Call(String),

    // Fist linked node is condition
    // Second node is expression is cond is true
    // Third node is expression if cond is false
    Conditional,

    // Idk about everything else on this one yet
    For { var_name: String },

    // Constant double val
    Number(f64),

    // String literal
    Literal(String),

    Variable(String),

    // Classic operation
    Operator(Op),
}

impl Expr {
    pub fn val_num(&self) -> f64 {
        match self {
            Expr::Number(num) => *num,
            _ => panic!("Expression was not num as was expected"),
        }
    }
}
#[derive(Debug)]
enum Op {
    Add,
    Sub,
    Div,
    Mult,
}

#[derive(Debug)]
enum Construct {
    Function(Func),
    Expression(Expr),
}

impl Construct {
    pub fn val_expr(&self) -> &Expr {
        match self {
            Construct::Expression(val) => val,
            _ => panic!("Construct was not expression as was expected"),
        }
    }
}

#[derive(Debug)]
enum Func {
    Definition {
        name: String,
        args: Vec<String>,
        precedence: usize,
    },
    Termination,
}
pub struct Node {
    construct: Construct,
    children: Vec<Box<Node>>,
}

#[derive(Debug)]
pub struct CodeGen<'a, 'ctx> {
    pub context: &'ctx Context,
    pub module: &'a Module<'ctx>,
    pub builder: &'a Builder<'ctx>,
}

impl<'a> Node {
    pub fn new_constant(val: f64) -> Self {
        Self {
            construct: Construct::Expression(Expr::Number(val)),
            children: Vec::new(),
        }
    }

    pub fn new_literal(string: String) -> Self {
        Self {
            construct: Construct::Expression(Expr::Literal(string)),
            children: Vec::new(),
        }
    }

    pub fn new_add(node1: Node, node2: Node) -> Self {
        Self {
            construct: Construct::Expression(Expr::Operator(Op::Add)),
            children: vec![Box::new(node1), Box::new(node2)],
        }
    }

    pub fn new_call(function: String, args: Vec<Box<Node>>) -> Self {
        Self {
            construct: Construct::Expression(Expr::Call(function)),
            children: args,
        }
    }

    pub fn main_init(entry_point: Node) -> Self {
        Self {
            construct: Construct::Function(Func::Definition {
                name: "main".to_string(),
                args: vec![],
                precedence: 0,
            }),
            children: vec![
                Box::new(entry_point),
                Box::new(Self {
                    construct: Construct::Function(Func::Termination),
                    children: vec![],
                }),
            ],
        }
    }

    pub fn print(&self) {
        println!("{:?}", self.construct);
        for node in &self.children {
            print!("{:?}\t", (*node).construct);
        }
    }

    pub fn constant_val(&self) -> f64 {
        self.construct.val_expr().val_num()
    }
}

impl<'a, 'ctx> CodeGen<'a, 'ctx> {
    pub fn codegen(&'a self, node: Node) {
        let f64_type = self.context.f64_type();
        let mut expression = f64_type.const_float(0.0);

        match &node.construct {
            Construct::Function(func) => self.gen_function(&func, expression),
            Construct::Expression(_expr) => panic!("Main function not added"),
        }

        for node in node.children {
            match &node.construct {
                Construct::Function(func) => self.gen_function(&func, expression),
                Construct::Expression(expr) => expression = self.gen_expression(&expr, &node),
            }
        }
    }

    fn gen_function(&'a self, function: &Func, expression: FloatValue) {
        match function {
            Func::Definition {
                name,
                args: _,
                precedence: _,
            } => {
                let f64_type = self.context.f64_type();
                // Made up args for now TODO: Implement actual arg handling
                let fn_type =
                    f64_type.fn_type(&[f64_type.into(), f64_type.into(), f64_type.into()], false);
                let function = self.module.add_function(name, fn_type, None);
                let basic_block = self.context.append_basic_block(function, "entry");
                self.builder.position_at_end(basic_block);
            }
            Func::Termination => {
                let _ = self
                    .builder
                    .build_return(Some(&expression.as_basic_value_enum()));
            }
        }
    }

    fn gen_expression(&'a self, expression: &Expr, node: &Node) -> FloatValue<'a> {
        match expression {
            Expr::Operator(op) => self.gen_operation(op, node),
            Expr::Number(_) => self.gen_constant(node),
            Expr::Call(func) => self.gen_call(func, node),
            _ => {
                panic!("Expression handling is not done correctly")
            }
        }
    }

    fn gen_constant(&'a self, node: &Node) -> FloatValue<'a> {
        let f64_type = self.context.f64_type();
        f64_type.const_float(node.constant_val())
    }

    fn gen_literal(&'a self, string: &String) -> GlobalValue<'a> {
        self.builder
            .build_global_string_ptr(string, "format_str")
            .unwrap()
    }

    fn gen_call(&'a self, func: &String, node: &Node) -> FloatValue<'a> {
        let mut args = Vec::new();
        for node in &node.children {
            args.push(
                match &node.construct {
                    Construct::Expression(Expr::Literal(lit)) => {
                        self.gen_literal(lit).as_basic_value_enum()
                    }
                    Construct::Expression(expr) => self.gen_expression(expr, node).into(),
                    _ => panic!(
                        "Can only provide expression or string literals as function arguments"
                    ),
                }
                .into(),
            );
        }

        let function = self.module.get_function(func).unwrap();

        let result = self.builder.build_call(function, &args, "printf_call");

        let f64_type = self.context.f64_type();
        match result {
            Ok(_) => f64_type.const_float(0.0),  // good code
            Err(_) => f64_type.const_float(1.0), // bad code
        }
    }

    fn gen_operation(&'a self, operation: &Op, node: &Node) -> FloatValue<'a> {
        match operation {
            Op::Add => {
                let val1 = self
                    .gen_expression((*node.children[0]).construct.val_expr(), &*node.children[0]);

                let val2 = self
                    .gen_expression((*node.children[1]).construct.val_expr(), &*node.children[1]);

                match self.builder.build_float_add(val1, val2, "Constant") {
                    Ok(data) => data,
                    Err(_) => panic!("Operation handling failed"),
                }
            }
            _ => panic!("Only add is implemented right now"),
        }
    }

    pub fn emit_code(
        context: &'ctx Context,
        builder: &'a Builder<'ctx>,
        module: &'a Module<'ctx>,
        main: Node,
    ) {
        let printf_type = context.i32_type().fn_type(
            &[context.ptr_type(inkwell::AddressSpace::default()).into()],
            true,
        );
        module.add_function("printf", printf_type, None);

        let generator = CodeGen {
            context,
            module,
            builder,
        };

        generator.codegen(main);

        let _ = module.print_to_stderr();
        let _ = module.print_to_file("output/test.txt");
    }
}

#[cfg(test)]
mod test {
    use inkwell::context::Context;

    use crate::emitter::{CodeGen, Node};

    #[test]
    fn test_basic_emission() {
        let context = Context::create();
        let module = context.create_module("test_module");
        let builder = context.create_builder();

        let n1 = Node::new_constant(2.0);
        let n2 = Node::new_constant(2.0);
        let n3 = Node::new_constant(2.0);
        let n4 = Node::new_constant(2.0);

        let n5 = Node::new_add(n1, n2);
        let n6 = Node::new_add(n3, n4);
        let n7 = Node::new_add(n5, n6);

        let arguments = vec![
            Box::new(Node::new_literal("hello world\nhows it swinging?\ncan you guess the number im thinking: %f\nhow about now%f\n".to_string())),
            Box::new(Node::new_constant(99.0)),
            Box::new(Node::new_constant(42.398))
        ];

        let n8 = Node::new_call("printf".to_string(), arguments);

        let n9 = Node::new_add(n7, n8);
        let main = Node::main_init(n9);

        CodeGen::emit_code(&context, &builder, &module, main);
    }
}
