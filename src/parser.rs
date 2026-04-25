//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::{
        Lexer,
        token::{self, Token},
    },
    parser::outdated_ast::{ASTBinaryOperator, ASTBinaryOperatorKind, ASTExpression, ASTStatement},
};
mod ast;
mod expression;
mod outdated_ast;

#[allow(dead_code)]
pub struct Parser {
    tokens: Vec<token::Token>,
    position: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn new() -> Self {
        Parser {
            tokens: Vec::new(),
            position: 0,
        }
    }

    pub fn from_tokens(tokens: Vec<token::Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn from_input(input: &str) -> Self {
        let lexer = Lexer::new(input);
        let mut tokens: Vec<Token> = Vec::new();
        while let Some(token) = Some(lexer.next_token()) {
            tokens.push(token);
        }
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn next_statement(&mut self) -> Option<ASTStatement> {
        self.parse_statement()
    }

    fn parse_statement(&mut self) -> Option<ASTStatement> {
        //let token = self.current()?;
        let expr = self.parse_expression()?;
        Some(ASTStatement::expression(expr))
    }

    fn parse_expression(&mut self) -> Option<ASTExpression> {
        self.parse_binary_expression(0)
    }

    fn parse_binary_expression(&mut self, precedence: u8) -> Option<ASTExpression> {
        let mut left = self.parse_primary_expression()?;
        while let Some(operator) = self.parse_binary_operator() {
            self.position += 1;
            let operator_precedence = operator.precedence();
            if operator_precedence < precedence {
                break;
            }
            let right: ASTExpression = self.parse_binary_expression(operator_precedence)?;
            left = ASTExpression::binary(operator, left, right);
        }

        Some(left)
    }

    fn parse_binary_operator(&mut self) -> Option<ASTBinaryOperator> {
        let token: Token = self.current()?;
        let kind: Option<ASTBinaryOperatorKind> = match token {
            token::Token::Plus => Some(ASTBinaryOperatorKind::Plus),
            token::Token::Minus => Some(ASTBinaryOperatorKind::Minus),
            token::Token::Asterisk => Some(ASTBinaryOperatorKind::Mult),
            token::Token::Slash => Some(ASTBinaryOperatorKind::Divide),
            _ => None,
        };
        kind.map(|kind: ASTBinaryOperatorKind| ASTBinaryOperator::new(kind, token.clone()))
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "numeric literals are currently represented as f64 in the AST"
    )]
    fn parse_primary_expression(&mut self) -> Option<ASTExpression> {
        let token: Token = self.current()?;
        // match basic expression types
        match token {
            token::Token::Integer(int) => {
                self.position += 1;
                Some(ASTExpression::number(int as f64))
            }
            token::Token::LParen => {
                self.position += 1;
                let expr: ASTExpression = self.parse_expression()?;
                let token: Token = self.current()?;
                assert_eq!(token, token::Token::RParen, "Expected Right Parentheses");
                self.position += 1;
                Some(ASTExpression::paren(expr))
            }
            _ => None,
        }
    }

    pub fn peek(&self, offset: usize) -> Option<Token> {
        self.tokens.get(self.position + offset).cloned()
    }

    fn current(&self) -> Option<Token> {
        self.peek(0)
    }
}
