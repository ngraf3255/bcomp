use crate::parser::ast::{AstNode, ExpressionNode};

pub struct PlusNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for PlusNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for PlusNode {}

impl PlusNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        PlusNode { lhs, rhs }
    }
}

pub struct MinusNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for MinusNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for MinusNode {}

impl MinusNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        MinusNode { lhs, rhs }
    }
}

pub struct MultNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for MultNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for MultNode {}

impl MultNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        MultNode { lhs, rhs }
    }
}

pub struct DivNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for DivNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for DivNode {}

impl DivNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        DivNode { lhs, rhs }
    }
}

pub struct IntNode {
    val: i64,
}

impl AstNode for IntNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for IntNode {}

impl IntNode {
    pub fn new(val: i64) -> Self {
        IntNode { val }
    }
}
