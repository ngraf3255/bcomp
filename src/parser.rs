//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::{Lexer, token::Token},
    parser::ast::{Line, Program, Statement},
};
mod ast;
mod expression;

#[allow(dead_code)]
pub struct Parser {
    lexer: Lexer<'static>,
    position: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn from_input(input: &'static str) -> Self {
        let lexer = Lexer::new(input);
        Self { lexer, position: 0 }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut lines = Vec::new();
        while self.lexer.next_token() != Token::Eof {
            lines.push(self.parse_line());
        }

        Program { lines }
    }

    pub fn parse_line(&mut self) -> Line {
        let line_num = self.lexer.peek().try_number();

        let statements = self.parse_statement_list();
        Line {
            number: line_num,
            statements,
        }
    }

    pub fn parse_statement_list(&mut self) -> Vec<Statement> {
        todo!()
    }
}
