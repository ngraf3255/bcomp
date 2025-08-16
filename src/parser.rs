//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::{
        Lexer,
        token::{self, Token},
    },
    parser::ast::{ASTExpression, ASTNumberExpression, ASTPlusExpression, ASTStatement},
};
pub mod ast;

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
        return self.parse_statement();
    }

    fn parse_statement(&mut self) -> Option<ASTStatement> {
        //let token = self.current()?;
        let expr = self.parse_expression()?;
        return Some(ASTStatement::expression(expr));
    }

    fn parse_expression(&mut self) -> Option<ASTExpression> {
        let token: Token = self.current()?;

        // Look ahead to see if this is part of a plus
        if self.position < self.tokens.len() - 2 {
            let next_token: Token = self.peek(1)?;
            match next_token {
                token::Token::Plus => {
                    let op_two: Token = self.peek(2)?;
                    self.position += 3;
                    return Some(ASTExpression::plus(
                        ASTNumberExpression::from(token.get_number()),
                        ASTNumberExpression::from(op_two.get_number()),
                    ));
                }
                token::Token::Minus => {
                    panic!()
                }
                _ => {}
            };
        }

        // match basic expression types
        match token {
            token::Token::Integer(int) => {
                self.position += 1;
                return Some(ASTExpression::number(int as f64));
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
