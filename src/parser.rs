//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::lexer::token;

#[derive(Debug)]
#[allow(dead_code)]
pub enum AstNode {
    Program(Vec<AstNode>),
    Statement(Box<AstNode>),
    Expression(Box<AstNode>),
    // Add more AST node variants as needed
}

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




    
    pub fn parse(&mut self) -> Result<AstNode, String> {
        unimplemented!()
    }

    fn parse_statement(&mut self) -> Result<AstNode, String> {
        unimplemented!()
    }

    fn parse_expression(&mut self) -> Result<AstNode, String> {
        unimplemented!()
    }
}
