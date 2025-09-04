//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::{
        Lexer,
        token::{self, Token},
    },
    parser::ast::{ASTBinaryOperator, ASTBinaryOperatorKind, ASTExpression, ASTStatement},
};
pub mod ast;

#[allow(dead_code)]
#[derive(PartialEq, Debug)]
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
            if token == Token::Eof {
                break;
            }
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
                if token != token::Token::RParen {
                    panic!("Expected Right Parentheses");
                }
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

#[cfg(test)]
mod test {

    use rstest::rstest;
    use std::{fs::read_to_string, time::Duration};

    use crate::lexer::token::Token;
    use crate::{lexer::Lexer, parser::Parser};

    #[rstest]
    #[timeout(Duration::from_millis(500))]
    fn test_parser_init(#[values("print.bsc", "assign.bsc")] file: &str) {
        // basic assertation

        assert_eq!(Parser::new().position, 0);

        // creates new lexer from provided input
        let path = env!("CARGO_MANIFEST_DIR").to_owned() + "/input/" + file;
        println!("{}", path);
        let contents = read_to_string(path).expect("File was not read in init");
        let lex = Lexer::new(&contents);

        // gets tokens from lexer
        let mut tokens: Vec<Token> = Vec::new();
        while let Some(token) = Some(lex.next_token()) {
            if token == Token::Eof {
                break;
            }
            tokens.push(token);
        }

        println!("Inputting data");

        let parser_tokens = Parser::from_tokens(tokens);
        let parser_raw = Parser::from_input(&contents);

        assert_eq!(parser_tokens, parser_raw);
    }
}
