use crate::parser::ast::{AstNode, ExpressionNode};

pub struct ProgramNode {
    main: FunctionNode,
}

impl AstNode for ProgramNode {
    fn visit_node(&self) {}
    fn codegen(&self) {}
}

pub struct Arguments {}

impl AstNode for Arguments {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

pub struct FunctionNode {
    name: String,
    arguments: Arguments,
    return_type: String,
    expr: Box<dyn ExpressionNode>,
}

impl AstNode for FunctionNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

struct AssignNode {
    name: String,
    expr: Box<dyn ExpressionNode>,
}

impl AstNode for AssignNode {
    fn visit_node(&self) {}
    fn codegen(&self) {}
}

impl ExpressionNode for AssignNode {}
