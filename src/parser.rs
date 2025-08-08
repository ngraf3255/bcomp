//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::token::{self, Token},
    parser::ast::ASTStatement,
};
pub mod ast;

#[allow(dead_code)]
pub struct Parser {
    tokens: Vec<token::Token>,
    position: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn new(tokens: Vec<token::Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }

    pub fn next_statement(&mut self) -> Option<ASTStatement> {
        return self.parse_statement();
    }

    pub fn peek(&self, offset: usize) -> Option<Token> {
        self.tokens.get(self.position + offset)
    }

    fn current(&self) -> Option<Token> {
        self.peek(0)
    }
}
