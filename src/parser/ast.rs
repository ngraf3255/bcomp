use crate::lexer::token::Token;
use crate::parser::nodes::*;

struct Ast {
    program: Option<ProgramNode>,
}

impl Ast {
    pub fn new() -> Self {
        Ast { program: None }
    }
}

pub trait AstNode {
    fn visit_node(&self);

    fn codegen(&self);
}

pub trait ExpressionNode: AstNode {}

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
        let mut ast: Ast = Ast::new();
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
    fn test_long_expression() {
        let mut ast: AST = AST::new();
        let mut lexer: Lexer = Lexer::new("7 - 30 * 8 / 2");
        let mut tokens: Vec<token::Token> = lexer.parse_tokens();
        let mut parser: Parser = Parser::from_tokens(tokens);
        while let Some(stmt) = parser.next_statement() {
            ast.add_statement(stmt);
        }
        ast.visualize();

        assert_eq!(1, 1);
    }
}
