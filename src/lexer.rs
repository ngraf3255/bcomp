//! The lexer will take the main source code and turn it into tokens
//!
//! The lexer is the first module called at entry, and is the first thing to touch the code being modified
//! TODO: Fill out the rest of the required rust documentation like the examples and such

use std::{cell::Cell, vec};

// We'll need to estable some kind of token system
pub mod token;

/// Lexer struct
///
/// We need a lifetime for the input string.
/// I wonder if it would be better to create a shared reference the main program is responsible for deleting
/// Maybe with like RC<str> or something
#[allow(dead_code)]
pub struct Lexer<'a> {
    input: &'a str,
    size: Cell<usize>,
    location: Cell<usize>,
    ch: char,
}

#[allow(dead_code, unused_variables)]
impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            size: input.chars().count().into(),
            location: 0.into(),
            ch: '\0',
        }
    }

    /// Parses the tokens of the input into a vector of tokens
    fn parse_tokens(&self) -> Vec<token::Token> {
        let mut tokens = vec![];

        while self.location.get() < self.size.get() {
            let tok = self.next_token();
            tokens.push(tok);
        }

        tokens
    }

    /// Reads the next token and incriments the current location
    ///
    /// If used while the location is out of bounds, the function returns 0x00
    fn read_char(&self) -> char {
        if self.location.get() < self.size.get() {
            let char = self.input.chars().nth(self.location.get()).unwrap();
            self.location.set(self.location.get() + 1);
            char // returns char
        } else {
            '\0'
        }
    }

    // Read the next token
    pub fn next_token(&self) -> token::Token {
        unimplemented!();
    }

    /// Take a look at the next character without incrimenting the location
    ///
    /// If used while the location is out of bounds, the function returns 0x00
    fn peek(&self) -> char {
        if self.location.get() < self.size.get() {
            self.input.chars().nth(self.location.get()).unwrap()
        } else {
            '\0'
        }
    }
}

#[cfg(test)]
mod test {
    use ntest::timeout;

    use crate::lexer::Lexer;

    #[test]
    #[timeout(100)]
    fn test_peek() {
        let lex = Lexer::new("Alphabet");

        assert_eq!(lex.peek(), 'A');
        assert_eq!(lex.peek(), 'A');
        assert_eq!(lex.peek(), 'A');
        assert_eq!(lex.read_char(), 'A');

        assert_eq!(lex.peek(), 'l');
    }

    #[test]
    #[timeout(100)]
    fn test_read_char() {
        let lex = Lexer::new("Alphabet");

        assert_eq!(lex.read_char(), 'A');
        assert_eq!(lex.read_char(), 'l');
        assert_eq!(lex.read_char(), 'p');
        assert_eq!(lex.read_char(), 'h');
        assert_eq!(lex.read_char(), 'a');
        assert_eq!(lex.read_char(), 'b');
        assert_eq!(lex.read_char(), 'e');
        assert_eq!(lex.read_char(), 't');
        assert_eq!(lex.read_char(), '\0');
        assert_eq!(lex.read_char(), '\0');
        assert_eq!(lex.read_char(), '\0');
    }
}
