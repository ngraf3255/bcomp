#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(warnings)]
#![deny(missing_docs)]

//! A compiler for the basic language

mod emitter;
mod lexer;
mod parser;

fn main() {
    println!("Hello, world!");
}
