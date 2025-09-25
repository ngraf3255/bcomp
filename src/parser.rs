//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use core::panic;

use crate::{
    error::BcompError,
    lexer::{
        Lexer,
        token::{self, Token},
    },
    parser::ast::ExpressionNode,
};
pub mod ast;
mod expressions;
mod nodes;
use expressions::*;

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

    /// Parses a comparison as a top level expression, since in the order of operations comparisons happen last
    fn parse_comparison(&mut self) -> Option<Box<dyn ExpressionNode>> {
        let left_side = self.parse_expression()?;

        let mut token = self.pop()?;
        if token.is_comparison() {
            // saves the current operation
            let operation = token.clone();

            let right_side = self.parse_expression()?;
            token = self.pop()?;

            // Match what our operation was
            Some(match operation {
                Token::Less => Box::new(LessNode::new(left_side, right_side)),
                Token::LessEqual => Box::new(LessEqualNode::new(left_side, right_side)),
                Token::Equal => Box::new(EqualNode::new(left_side, right_side)),
                Token::Greater => Box::new(GreaterNode::new(left_side, right_side)),
                Token::GreaterEqual => Box::new(GreaterEqualNode::new(left_side, right_side)),
                _ => panic!("Invalid operation provided"),
            })
        } else {
            None
        }
    }

    fn parse_expression(&mut self) -> Option<Box<dyn ExpressionNode>> {
        let mut left_expression = self.parse_factor()?;

        let mut token = self.pop()?;

        // while multiplication or divide
        while token == token::Token::Plus || token == token::Token::Minus {
            let operation = token.clone();
            let next_factor = self.parse_factor()?;
            match operation {
                Token::Star => {
                    left_expression = Box::new(MultNode::new(left_expression, next_factor))
                }
                Token::Slash => {
                    left_expression = Box::new(DivNode::new(left_expression, next_factor))
                }
                _ => panic!("Unknown factor found"),
            }

            // grabs next token
            token = self.pop()?;
        }

        Some(left_expression)
    }

    fn parse_factor(&mut self) -> Option<Box<dyn ExpressionNode>> {
        let mut left_factor = self.parse_id()?;

        let mut token = self.pop()?;

        // while multiplication or divide
        while token == token::Token::Star || token == token::Token::Slash {
            let operation = token.clone();
            let next_factor = self.parse_id()?;
            match operation {
                Token::Star => left_factor = Box::new(MultNode::new(left_factor, next_factor)),
                Token::Slash => left_factor = Box::new(DivNode::new(left_factor, next_factor)),
                _ => panic!("Unknown factor found"),
            }

            // grabs next token
            token = self.pop()?;
        }

        Some(left_factor)
    }

    fn parse_id(&mut self) -> Option<Box<dyn ExpressionNode>> {
        // Current token is right before the id type
        match self.pop()? {
            Token::Integer(val) => Some(Box::new(IntNode::new(val))),
            _ => panic!("Invalid id found"),
        }
    }

    pub fn peek(&self, offset: usize) -> Option<Token> {
        self.tokens.get(self.position + offset).cloned()
    }

    fn current(&self) -> Option<Token> {
        self.peek(0)
    }

    /// Gets the next token an incriments the current position
    fn pop(&mut self) -> Option<Token> {
        self.position += 1;
        self.peek(0)
    }

    fn expect(&self, token: token::Token) -> Result<(), BcompError> {
        if self.current() != Some(token) {
            panic!("Uh oh");
            Err(BcompError::ParseError(format!(
                "Invalid token found at location {}",
                self.position
            )))
        } else {
            Ok(())
        }
    }
}
