#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(warnings)]
#![deny(missing_docs)]

//! A compiler for the basic language

use crate::parser::Parser;

mod emitter;
mod lexer;
mod parser;

fn main() {
    let mut parser = Parser::from_input("1");

    let _program = parser.parse_program();
}
