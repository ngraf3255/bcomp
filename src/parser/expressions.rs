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

pub struct LessNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for LessNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for LessNode {}

impl LessNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        LessNode { lhs, rhs }
    }
}

pub struct LessEqualNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for LessEqualNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for LessEqualNode {}

impl LessEqualNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        LessEqualNode { lhs, rhs }
    }
}

pub struct EqualNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for EqualNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for EqualNode {}

impl EqualNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        EqualNode { lhs, rhs }
    }
}

pub struct GreaterNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for GreaterNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for GreaterNode {}

impl GreaterNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        GreaterNode { lhs, rhs }
    }
}

pub struct GreaterEqualNode {
    lhs: Box<dyn ExpressionNode>,
    rhs: Box<dyn ExpressionNode>,
}

impl AstNode for GreaterEqualNode {
    fn codegen(&self) {}
    fn visit_node(&self) {}
}

impl ExpressionNode for GreaterEqualNode {}

impl GreaterEqualNode {
    pub fn new(lhs: Box<dyn ExpressionNode>, rhs: Box<dyn ExpressionNode>) -> Self {
        GreaterEqualNode { lhs, rhs }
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
