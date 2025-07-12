//! The lexer will take the main source code and turn it into tokens
//! 
//! The lexer is the first module called at entry, and is the first thing to touch the code being modified
//! TODO: Fill out the rest of the required rust documentation like the examples and such

// We'll need to estable some kind of token system
use token::Token;

pub mod token;


/// Lexer struct
/// 
/// We need a lifetime for the input string.
/// I wonder if it would be better to create a shared reference the main program is responsible for deleting
/// Maybe with like RC<str> or something
#[allow(dead_code)]
pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
    read_position: usize,
    ch: Option<char>,
}

#[allow(dead_code, unused_variables)]
impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        unimplemented!();
    }

    fn read_char(&mut self) {
        unimplemented!();
    }

    pub fn next_token(&mut self) -> Token {
        unimplemented!();
    }
}