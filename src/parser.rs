//! Parser to convert tokens into AST
//!
//! This is one of the harder modules to create as I am not familiar with it at all
//! Do not be afraid to modify any of the strucutre I have laid out here
use crate::{
    lexer::{Lexer, token::Token},
    parser::{
        ast::{Line, PrintItem, Program, Statement},
        expression::Expression,
    },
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
        let mut statements = Vec::new();

        while !matches!(self.lexer.peek(), Token::Eof | Token::Semicolon) {
            statements.push(self.parse_statement());

            if self.lexer.peek() == Token::Colon {
                self.lexer.next_token();
            } else {
                break;
            }
        }

        if self.lexer.peek() == Token::Semicolon {
            self.lexer.next_token();
        }

        statements
    }

    fn parse_statement(&mut self) -> Statement {
        match self.lexer.peek() {
            Token::End => {
                self.lexer.next_token();
                Statement::End
            }
            Token::Return => {
                self.lexer.next_token();
                Statement::Return
            }
            Token::Rem => {
                self.lexer.next_token();
                Statement::Rem(None)
            }
            Token::Print => self.parse_print_statement(),
            _ => Statement::Expression(self.parse_expression()),
        }
    }

    fn parse_print_statement(&mut self) -> Statement {
        self.lexer.next_token();
        let mut items = Vec::new();

        while !matches!(
            self.lexer.peek(),
            Token::Colon | Token::Eof | Token::Semicolon
        ) {
            let item = match self.lexer.next_token() {
                Token::String(value) => PrintItem::String(value),
                Token::Char(value) => PrintItem::Char(value),
                Token::Integer(value) => PrintItem::Expression(Expression::integer(value)),
                Token::Float(value) => PrintItem::Expression(Expression::float(value)),
                Token::Identifier(value) => PrintItem::Expression(Expression::identifier(value)),
                _ => break,
            };
            items.push(item);

            if matches!(self.lexer.peek(), Token::Comma | Token::Semicolon) {
                self.lexer.next_token();
            }
        }

        Statement::Print { items }
    }

    fn parse_expression(&mut self) -> Expression {
        match self.lexer.next_token() {
            Token::Integer(value) => Expression::integer(value),
            Token::Float(value) => Expression::float(value),
            Token::String(value) => Expression::string(value),
            Token::Char(value) => Expression::char(value),
            Token::Identifier(value) => Expression::identifier(value),
            token => panic!("Expected expression, got {token:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::{
        Parser,
        ast::{PrintItem, Statement},
        expression::Expression,
    };

    #[test]
    fn parse_single_statement_list() {
        let mut parser = Parser::from_input("end;");

        assert_eq!(parser.parse_statement_list(), vec![Statement::End]);
    }

    #[test]
    fn parse_colon_separated_statement_list() {
        let mut parser = Parser::from_input("print \"HI\": return: end;");

        assert_eq!(
            parser.parse_statement_list(),
            vec![
                Statement::Print {
                    items: vec![PrintItem::String("\"HI\"".to_string())]
                },
                Statement::Return,
                Statement::End,
            ]
        );
    }

    #[test]
    fn parse_expression_statement_list() {
        let mut parser = Parser::from_input("x;");

        assert_eq!(
            parser.parse_statement_list(),
            vec![Statement::Expression(Expression::identifier(
                "x".to_string()
            ))]
        );
    }
}
