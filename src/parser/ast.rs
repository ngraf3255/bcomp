//! Defines the AST types for the language and the grammar for how it is composed.
//!
//! This grammar only handles the keywords currently produced by the lexer:
//! `print`, `let`, `if`, `then`, `else`, `for`, `to`, `next`, `goto`, `gosub`,
//! `return`, `end`, and `rem`.
//!
//! Modified from the source here:
//! <https://gist.github.com/rkalz/faf947006ef0f63d52dc4c1643770f6f>
//!
//! BNF grammar for the language:
//!
//! ```text
//! <program>              ::= <line>*
//! <line>                 ::= <line-number>? <statement-list>
//! <line-number>          ::= <integer>
//! <statement-list>       ::= <statement> | <statement> ":" <statement-list>
//!
//! <statement>            ::= <assignment-statement>
//!                          | <branch-statement>
//!                          | <loop-statement>
//!                          | <io-statement>
//!                          | <subroutine-statement>
//!                          | <terminal-statement>
//!                          | <remark-statement>
//!                          | <expression>
//!
//! <assignment-statement> ::= "let" <identifier> "=" <expression>
//!                          | <identifier> "=" <expression>
//!
//! <branch-statement>     ::= "if" <expression> "then" <then-clause> <else-clause>?
//!                          | "goto" <target>
//! <then-clause>          ::= <target> | <statement>
//! <else-clause>          ::= "else" <then-clause>
//! <target>               ::= <line-number> | <expression>
//!
//! <loop-statement>       ::= "for" <identifier> "=" <expression> "to" <expression>
//!                          | "next" <identifier>?
//!
//! <io-statement>         ::= "print" <print-list>?
//! <print-list>           ::= <print-item> | <print-item> <print-separator> <print-list>
//! <print-item>           ::= <expression> | <string> | <char>
//! <print-separator>      ::= "," | ";"
//!
//! <subroutine-statement> ::= "gosub" <target>
//!                          | "return"
//!
//! <terminal-statement>   ::= "end"
//! <remark-statement>     ::= "rem" <remark-text>?
//! <remark-text>          ::= <string> | <identifier> | <expression>
//!
//! <expression>           ::= <comparison-expression>
//! <comparison-expression>::= <additive-expression>
//!                          | <additive-expression> <comparison-operator> <additive-expression>
//! <comparison-operator>  ::= "=" | "<" | ">" | "<=" | ">=" | "<>"
//! <additive-expression>  ::= <multiplicative-expression>
//!                          | <additive-expression> "+" <multiplicative-expression>
//!                          | <additive-expression> "-" <multiplicative-expression>
//! <multiplicative-expression>
//!                         ::= <primary-expression>
//!                          | <multiplicative-expression> "*" <primary-expression>
//!                          | <multiplicative-expression> "/" <primary-expression>
//! <primary-expression>   ::= <integer>
//!                          | <float>
//!                          | <identifier>
//!                          | "(" <expression> ")"
//!
//! <identifier>           ::= lexer identifier token
//! <integer>              ::= lexer integer token
//! <float>                ::= lexer float token
//! <string>               ::= lexer string token
//! <char>                 ::= lexer char token
//! ```
#![allow(dead_code)]

use crate::parser::expression::Expression;

#[derive(Debug, PartialEq)]
pub struct Program {
    pub lines: Vec<Line>,
}

#[derive(Debug, PartialEq)]
pub struct Line {
    pub number: Option<i64>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Let {
        name: String,
        value: Expression,
    },
    Print {
        items: Vec<PrintItem>,
    },
    If {
        condition: Expression,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    For {
        name: String,
        start: Expression,
        end: Expression,
    },
    Next {
        name: Option<String>,
    },
    Goto(Target),
    Gosub(Target),
    Return,
    End,
    Rem(Option<String>),
    Expression(Expression),
}

#[derive(Debug, PartialEq)]
pub enum Target {
    Line(i64),
    Expression(Expression),
}

#[derive(Debug, PartialEq)]
pub enum PrintItem {
    Expression(Expression),
    String(String),
    Char(char),
}
