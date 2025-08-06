pub struct AST {
    pub statements: Vec<ASTStatement>,
}

pub enum ASTStatementKind {
    Expression(ASTExpression),
}

pub struct ASTStatement {
    kind: ASTStatementKind,
}

pub enum ASTExpressionKind {
    Statement(ASTStatement),
}

pub struct ASTExpression {
    kind: ASTExpressionKind,
}
