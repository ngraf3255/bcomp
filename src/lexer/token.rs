//! A mandatory part of the lexer
//! 
//! The tokens are just all the BASIC keywords
//! I just copied this from online sources


#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Print,
    Let,
    If,
    Then,
    Else,
    For,
    To,
    Next,
    Goto,
    Gosub,
    Return,
    End,
    Rem, // Remark/comment

    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    Identifier(String),

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    NotEqual,

    // Symbols
    LeftParen,
    RightParen,
    Comma,
    Colon,
    Semicolon,

    // End of input
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}