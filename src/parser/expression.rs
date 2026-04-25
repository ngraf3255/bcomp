//! Expression AST nodes.

#![allow(dead_code)]

use crate::lexer::token::Token;

/// An expression node in the AST.
#[derive(Debug, PartialEq)]
pub enum Expression {
    /// A literal value.
    Literal(LiteralExpression),
    /// A named variable or symbol.
    Identifier(IdentifierExpression),
    /// A binary operation.
    Binary(BinaryExpression),
    /// A parenthesized expression.
    Grouping(GroupingExpression),
}

/// A literal expression value.
#[derive(Debug, PartialEq)]
pub enum LiteralExpression {
    /// An integer literal.
    Integer(i64),
    /// A floating point literal.
    Float(f64),
    /// A string literal.
    String(String),
    /// A character literal.
    Char(char),
}

/// An identifier expression.
#[derive(Debug, PartialEq)]
pub struct IdentifierExpression {
    name: String,
}

/// A binary expression.
#[derive(Debug, PartialEq)]
pub struct BinaryExpression {
    left: Box<Expression>,
    operator: BinaryOperator,
    right: Box<Expression>,
}

/// A parenthesized expression.
#[derive(Debug, PartialEq)]
pub struct GroupingExpression {
    expression: Box<Expression>,
}

/// A binary expression operator.
#[derive(Debug, PartialEq)]
pub enum BinaryOperator {
    /// Addition.
    Plus,
    /// Subtraction.
    Minus,
    /// Multiplication.
    Multiply,
    /// Division.
    Divide,
    /// Equality comparison.
    Equal,
    /// Less-than comparison.
    Less,
    /// Greater-than comparison.
    Greater,
    /// Less-than-or-equal comparison.
    LessEqual,
    /// Greater-than-or-equal comparison.
    GreaterEqual,
    /// Not-equal comparison.
    NotEqual,
}

impl Expression {
    /// Creates an integer literal expression.
    pub fn integer(value: i64) -> Self {
        Self::Literal(LiteralExpression::Integer(value))
    }

    /// Creates a floating point literal expression.
    pub fn float(value: f64) -> Self {
        Self::Literal(LiteralExpression::Float(value))
    }

    /// Creates a string literal expression.
    pub fn string(value: String) -> Self {
        Self::Literal(LiteralExpression::String(value))
    }

    /// Creates a character literal expression.
    pub fn char(value: char) -> Self {
        Self::Literal(LiteralExpression::Char(value))
    }

    /// Creates an identifier expression.
    pub fn identifier(name: String) -> Self {
        Self::Identifier(IdentifierExpression { name })
    }

    /// Creates a binary expression.
    pub fn binary(left: Self, operator: BinaryOperator, right: Self) -> Self {
        Self::Binary(BinaryExpression {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }

    /// Creates a parenthesized expression.
    pub fn grouping(expression: Self) -> Self {
        Self::Grouping(GroupingExpression {
            expression: Box::new(expression),
        })
    }
}

impl IdentifierExpression {
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl BinaryExpression {
    pub fn left(&self) -> &Expression {
        &self.left
    }

    pub fn operator(&self) -> &BinaryOperator {
        &self.operator
    }

    pub fn right(&self) -> &Expression {
        &self.right
    }
}

impl GroupingExpression {
    pub fn expression(&self) -> &Expression {
        &self.expression
    }
}

impl BinaryOperator {
    /// Returns the binding precedence for this operator.
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Equal
            | Self::Less
            | Self::Greater
            | Self::LessEqual
            | Self::GreaterEqual
            | Self::NotEqual => 1,
            Self::Plus | Self::Minus => 2,
            Self::Multiply | Self::Divide => 3,
        }
    }

    /// Converts a lexer token into a binary operator, when possible.
    pub fn from_token(token: &Token) -> Option<Self> {
        match token {
            Token::Plus => Some(Self::Plus),
            Token::Minus => Some(Self::Minus),
            Token::Asterisk | Token::Star => Some(Self::Multiply),
            Token::Slash => Some(Self::Divide),
            Token::Equal => Some(Self::Equal),
            Token::Less => Some(Self::Less),
            Token::Greater => Some(Self::Greater),
            Token::LessEqual => Some(Self::LessEqual),
            Token::GreaterEqual => Some(Self::GreaterEqual),
            Token::NotEqual => Some(Self::NotEqual),
            _ => None,
        }
    }
}

impl From<i64> for Expression {
    fn from(value: i64) -> Self {
        Self::integer(value)
    }
}

impl From<f64> for Expression {
    fn from(value: f64) -> Self {
        Self::float(value)
    }
}

#[cfg(test)]
mod tests {
    use super::{BinaryOperator, Expression};
    use crate::lexer::token::Token;

    #[test]
    fn binary_operator_from_token() {
        assert_eq!(
            BinaryOperator::from_token(&Token::Plus),
            Some(BinaryOperator::Plus)
        );
        assert_eq!(
            BinaryOperator::from_token(&Token::LessEqual),
            Some(BinaryOperator::LessEqual)
        );
        assert_eq!(BinaryOperator::from_token(&Token::Print), None);
    }

    #[test]
    fn binary_expression_node() {
        let expression = Expression::binary(
            Expression::integer(1),
            BinaryOperator::Plus,
            Expression::identifier("x".to_string()),
        );

        assert_eq!(
            expression,
            Expression::Binary(super::BinaryExpression {
                left: Box::new(Expression::integer(1)),
                operator: BinaryOperator::Plus,
                right: Box::new(Expression::identifier("x".to_string())),
            })
        );
    }
}
