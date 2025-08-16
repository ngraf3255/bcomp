#[derive(Debug, PartialEq)]
pub struct AST {
    pub statements: Vec<ASTStatement>,
}

#[derive(Debug, PartialEq)]
pub enum ASTStatementKind {
    Expression(ASTExpression),
}

#[derive(Debug, PartialEq)]
pub struct ASTStatement {
    kind: ASTStatementKind,
}

#[derive(Debug, PartialEq)]
pub enum ASTExpressionKind {
    Number(ASTNumberExpression),
    Plus(ASTOpExpression),
    Minus(ASTOpExpression),
    Asterisk(ASTOpExpression),
    Slash(ASTOpExpression),
}

#[derive(Debug, PartialEq)]
pub struct ASTNumberExpression {
    number: f64,
}

#[derive(Debug, PartialEq)]
pub struct ASTOpExpression {
    kind: ASTOpExpressionKind,
    operand_one: ASTExpression,
    operand_two: ASTExpression,
}

#[derive(Debug, PartialEq)]
pub enum ASTOpExpressionKind {
    Plus,
    Minus,
    Mult,
    Divide,
}
impl From<f64> for ASTNumberExpression {
    fn from(value: f64) -> Self {
        ASTNumberExpression { number: value }
    }
}

#[derive(Debug, PartialEq)]
pub struct ASTExpression {
    kind: ASTExpressionKind,
}

impl ASTStatement {
    pub fn new(kind: ASTStatementKind) -> Self {
        ASTStatement { kind }
    }

    pub fn expression(expr: ASTExpression) -> Self {
        ASTStatement::new(ASTStatementKind::Expression(expr))
    }
}

impl ASTExpression {
    pub fn new(kind: ASTExpressionKind) -> Self {
        ASTExpression { kind }
    }

    pub fn number(number: f64) -> Self {
        ASTExpression::new(ASTExpressionKind::Number(ASTNumberExpression { number }))
    }
}

impl ASTOpExpression {
    pub fn plus(term_one: ASTExpression, term_two: ASTExpression) -> Self {
        ASTOpExpression {
            kind: ASTOpExpressionKind::Plus,
            operand_one: term_one,
            operand_two: term_two,
        }
    }
    pub fn minus(term_one: ASTExpression, term_two: ASTExpression) -> Self {
        ASTOpExpression {
            kind: ASTOpExpressionKind::Minus,
            operand_one: term_one,
            operand_two: term_two,
        }
    }
    pub fn mult(term_one: ASTExpression, term_two: ASTExpression) -> Self {
        ASTOpExpression {
            kind: ASTOpExpressionKind::Mult,
            operand_one: term_one,
            operand_two: term_two,
        }
    }
    pub fn divide(term_one: ASTExpression, term_two: ASTExpression) -> Self {
        ASTOpExpression {
            kind: ASTOpExpressionKind::Divide,
            operand_one: term_one,
            operand_two: term_two,
        }
    }

    pub fn get_operands(&self) -> (ASTExpression, ASTExpression) {
        return (self.operand_one, self.operand_two);
    }
}

#[allow(unused)]
#[allow(dead_code)]
impl AST {
    pub fn new() -> Self {
        Self {
            statements: Vec::new(),
        }
    }

    pub fn add_statement(&mut self, statement: ASTStatement) {
        self.statements.push(statement);
    }

    pub fn visit(&mut self, visitor: &mut dyn ASTVisitor) {
        for statement in &self.statements {
            visitor.visit_statement(statement);
        }
    }

    pub fn visualize(&mut self) -> () {
        let mut printer = ASTPrinter { indent: 0 };
        self.visit(&mut printer);
    }
}

pub trait ASTVisitor {
    fn do_visit_statement(&mut self, statement: &ASTStatement) {
        match &statement.kind {
            ASTStatementKind::Expression(expr) => {
                self.visit_expression(expr);
            }
        }
    }
    fn visit_statement(&mut self, statement: &ASTStatement) {
        self.do_visit_statement(statement);
    }
    fn do_visit_expression(&mut self, expression: &ASTExpression) {
        match &expression.kind {
            ASTExpressionKind::Number(num) => {
                self.visit_number(&num);
            }
            _ => panic!("IDFK"),
        }
    }
    fn visit_expression(&mut self, expression: &ASTExpression) {
        self.do_visit_expression(expression);
    }
    fn visit_number(&mut self, number: &ASTNumberExpression);
    fn visit_operator(&mut self, op: &ASTOpExpression);
}

pub struct ASTPrinter {
    indent: usize,
}

const INDENT_LEVEL: usize = 2;
impl ASTVisitor for ASTPrinter {
    fn visit_number(&mut self, number: &ASTNumberExpression) {
        self.print_with_indent(&format!("Number: {}", number.number));
    }

    fn visit_statement(&mut self, statement: &ASTStatement) {
        self.print_with_indent("Statement");
        self.indent += INDENT_LEVEL;
        ASTVisitor::do_visit_statement(self, statement);
        self.indent -= INDENT_LEVEL;
    }

    fn visit_expression(&mut self, expression: &ASTExpression) {
        self.print_with_indent("Expression");
        self.indent += INDENT_LEVEL;
        ASTVisitor::do_visit_expression(self, expression);
        self.indent -= INDENT_LEVEL;
    }

    fn visit_operator(&mut self, operator: &ASTOpExpression) {
        self.print_with_indent("Expression: +");
        self.indent += INDENT_LEVEL;
        self.visit_number(term_one);
        self.visit_number(term_two);
        self.indent -= INDENT_LEVEL;
    }
}

impl ASTPrinter {
    fn print_with_indent(&mut self, text: &str) {
        println!("{}{}", " ".repeat(self.indent), text);
    }
}

#[allow(unused)]
mod test {
    use crate::{
        lexer::{Lexer, token},
        parser::{Parser, ast::*},
    };
    use ntest::timeout;

    #[test]
    #[timeout(100)]
    fn test_basic_output() {
        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("22");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            println!("HI");
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(
            ast,
            AST {
                statements: vec![ASTStatement {
                    kind: ASTStatementKind::Expression(ASTExpression {
                        kind: ASTExpressionKind::Number(ASTNumberExpression { number: 22.0 })
                    })
                }]
            }
        );
    }

    #[test]
    #[timeout(500)]
    fn test_basic_addition() {
        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("22 + 22");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(0, 1);
    }
}
