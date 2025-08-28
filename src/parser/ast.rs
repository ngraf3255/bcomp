use crate::lexer::token::Token;

#[derive(Debug, PartialEq)]
#[allow(clippy::upper_case_acronyms)]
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
pub struct ASTExpression {
    kind: ASTExpressionKind,
}

#[derive(Debug, PartialEq)]
pub enum ASTExpressionKind {
    Number(ASTNumberExpression),
    Binary(ASTBinaryExpression),
    Paren(ASTParenExpression),
}

#[derive(Debug, PartialEq)]
pub struct ASTBinaryExpression {
    left: Box<ASTExpression>,
    operator: ASTBinaryOperator,
    right: Box<ASTExpression>,
}

#[derive(Debug, PartialEq)]
pub struct ASTBinaryOperator {
    kind: ASTBinaryOperatorKind,
    token: Token,
}

#[derive(Debug, PartialEq)]
pub enum ASTBinaryOperatorKind {
    Plus,
    Minus,
    Mult,
    Divide,
}

#[derive(Debug, PartialEq)]
pub struct ASTParenExpression {
    expression: Box<ASTExpression>,
}

impl ASTBinaryOperator {
    pub fn new(kind: ASTBinaryOperatorKind, token: Token) -> Self {
        ASTBinaryOperator { kind, token }
    }

    pub fn precedence(&self) -> u8 {
        match self.kind {
            ASTBinaryOperatorKind::Plus => 1,
            ASTBinaryOperatorKind::Minus => 1,
            ASTBinaryOperatorKind::Divide => 2,
            ASTBinaryOperatorKind::Mult => 2,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ASTNumberExpression {
    number: f64,
}

impl From<f64> for ASTNumberExpression {
    fn from(value: f64) -> Self {
        ASTNumberExpression { number: value }
    }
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

    pub fn binary(operator: ASTBinaryOperator, left: ASTExpression, right: ASTExpression) -> Self {
        ASTExpression::new(ASTExpressionKind::Binary(ASTBinaryExpression {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }))
    }

    pub fn paren(paren_expression: ASTExpression) -> Self {
        ASTExpression::new(ASTExpressionKind::Paren(ASTParenExpression {
            expression: Box::new(paren_expression),
        }))
    }
}

impl From<f64> for ASTExpression {
    fn from(value: f64) -> Self {
        Self {
            kind: ASTExpressionKind::Number(ASTNumberExpression { number: value }),
        }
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

    pub fn visualize(&mut self) {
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
                self.visit_number(num);
            }
            ASTExpressionKind::Binary(expr) => {
                self.visit_binary_expression(expr);
            }
            ASTExpressionKind::Paren(expr) => {
                self.visit_paren_expression(expr);
            }
        }
    }
    fn visit_expression(&mut self, expression: &ASTExpression) {
        self.do_visit_expression(expression);
    }
    fn visit_number(&mut self, number: &ASTNumberExpression);

    fn visit_binary_expression(&mut self, binary_expression: &ASTBinaryExpression) {
        self.visit_expression(&binary_expression.left);
        self.visit_expression(&binary_expression.right);
    }
    fn visit_paren_expression(&mut self, paren_expr: &ASTParenExpression) {
        self.visit_expression(&paren_expr.expression);
    }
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

    fn visit_binary_expression(&mut self, binary_expression: &ASTBinaryExpression) {
        self.print_with_indent("Binary Expression:");
        self.indent += INDENT_LEVEL;
        self.print_with_indent(&format!("Operator {:?}", binary_expression.operator.kind));
        self.visit_expression(&binary_expression.left);
        self.visit_expression(&binary_expression.right);
        self.indent -= INDENT_LEVEL;
    }

    fn visit_paren_expression(&mut self, paren_expr: &ASTParenExpression) {
        self.print_with_indent("Parenthesized Expression: ");
        self.indent += INDENT_LEVEL;
        self.visit_expression(&paren_expr.expression);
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
    fn test_basic_addition() {
        // I will sacrifice a goat to get this test to work
        /*
                     ,,~~--___---,
                    /            .~,
              /  _,~             )
             (_-(~)   ~, ),,,(  /'
              Z6  .~`' ||     \ |
              /_,/     ||      ||
        ~~~~~~~~~~~~~~~W`~~~~~~W`~~~~~~~~~
         */

        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("22 + 22");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(
            ast,
            AST {
                statements: vec![ASTStatement {
                    kind: ASTStatementKind::Expression(ASTExpression {
                        kind: ASTExpressionKind::Binary(ASTBinaryExpression {
                            left: Box::new(22.0.into()),
                            operator: ASTBinaryOperator {
                                kind: ASTBinaryOperatorKind::Plus,
                                token: Token::Plus
                            },
                            right: Box::new(22.0.into())
                        })
                    })
                }]
            }
        );
    }

    #[test]
    #[timeout(100)]
    fn test_paren_expression() {
        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("(22 + 23) * 24");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(
            ast,
            AST {
                statements: vec![ASTStatement {
                    kind: ASTStatementKind::Expression(ASTExpression {
                        kind: ASTExpressionKind::Binary(ASTBinaryExpression {
                            left: Box::new(ASTExpression {
                                kind: ASTExpressionKind::Paren(ASTParenExpression {
                                    expression: Box::new(ASTExpression {
                                        kind: ASTExpressionKind::Binary(ASTBinaryExpression {
                                            left: Box::new(22.0.into()),
                                            operator: ASTBinaryOperator {
                                                kind: ASTBinaryOperatorKind::Plus,
                                                token: token::Token::Plus
                                            },
                                            right: Box::new(23.0.into())
                                        })
                                    })
                                })
                            }),
                            operator: ASTBinaryOperator {
                                kind: ASTBinaryOperatorKind::Mult,
                                token: token::Token::Asterisk
                            },
                            right: Box::new(24.0.into())
                        })
                    })
                }]
            }
        );
    }

    #[test]
    #[timeout(100)]
    fn test_paren_expression() {
        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("(22 + 23) * 24");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(
            ast,
            AST {
                statements: vec![ASTStatement {
                    kind: ASTStatementKind::Expression(ASTExpression {
                        kind: ASTExpressionKind::Binary(ASTBinaryExpression {
                            left: Box::new(ASTExpression {
                                kind: ASTExpressionKind::Paren(ASTParenExpression {
                                    expression: Box::new(ASTExpression {
                                        kind: ASTExpressionKind::Binary(ASTBinaryExpression {
                                            left: Box::new(22.0.into()),
                                            operator: ASTBinaryOperator {
                                                kind: ASTBinaryOperatorKind::Plus,
                                                token: token::Token::Plus
                                            },
                                            right: Box::new(23.0.into())
                                        })
                                    })
                                })
                            }),
                            operator: ASTBinaryOperator {
                                kind: ASTBinaryOperatorKind::Mult,
                                token: token::Token::Asterisk
                            },
                            right: Box::new(24.0.into())
                        })
                    })
                }]
            }
        );
    }
}
