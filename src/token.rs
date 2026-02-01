//! Zynt Token Definitions
//!
//! This module defines all token types that the Zynt lexer can produce.
//! Designed for token efficiency and clear machine parsing.

use std::fmt;

/// Represents the position in source code for error reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self { start, end, line, column }
    }
}

/// All possible token types in Zynt.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Literals
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Null,

    // Identifiers & Keywords
    Ident(String),
    Let,
    Fn,
    If,
    Else,
    Return,
    Loop,
    While,
    For,
    In,
    Break,
    Continue,

    // Operators
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    Eq,          // =
    EqEq,        // ==
    BangEq,      // !=
    Lt,          // <
    Gt,          // >
    LtEq,        // <=
    GtEq,        // >=
    And,         // &&
    Or,          // ||
    Bang,        // !
    Pipe,        // |
    PipeGt,      // |> (pipe operator for chaining)
    Arrow,       // =>

    // Compound Assignment
    PlusEq,      // +=
    MinusEq,     // -=
    StarEq,      // *=
    SlashEq,     // /=
    PercentEq,   // %=

    // Delimiters
    LParen,      // (
    RParen,      // )
    LBrace,      // {
    RBrace,      // }
    LBracket,    // [
    RBracket,    // ]
    Comma,       // ,
    Colon,       // :
    Semicolon,   // ;
    Dot,         // .

    // Special
    Eof,
    Newline,
    Comment(String),
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::Int(n) => write!(f, "Int({})", n),
            TokenType::Float(n) => write!(f, "Float({})", n),
            TokenType::String(s) => write!(f, "String(\"{}\")", s),
            TokenType::Bool(b) => write!(f, "Bool({})", b),
            TokenType::Null => write!(f, "Null"),
            TokenType::Ident(s) => write!(f, "Ident({})", s),
            TokenType::Let => write!(f, "let"),
            TokenType::Fn => write!(f, "fn"),
            TokenType::If => write!(f, "if"),
            TokenType::Else => write!(f, "else"),
            TokenType::Return => write!(f, "return"),
            TokenType::Loop => write!(f, "loop"),
            TokenType::While => write!(f, "while"),
            TokenType::For => write!(f, "for"),
            TokenType::In => write!(f, "in"),
            TokenType::Break => write!(f, "break"),
            TokenType::Continue => write!(f, "continue"),
            TokenType::Plus => write!(f, "+"),
            TokenType::Minus => write!(f, "-"),
            TokenType::Star => write!(f, "*"),
            TokenType::Slash => write!(f, "/"),
            TokenType::Percent => write!(f, "%"),
            TokenType::Eq => write!(f, "="),
            TokenType::EqEq => write!(f, "=="),
            TokenType::BangEq => write!(f, "!="),
            TokenType::Lt => write!(f, "<"),
            TokenType::Gt => write!(f, ">"),
            TokenType::LtEq => write!(f, "<="),
            TokenType::GtEq => write!(f, ">="),
            TokenType::And => write!(f, "&&"),
            TokenType::Or => write!(f, "||"),
            TokenType::Bang => write!(f, "!"),
            TokenType::Pipe => write!(f, "|"),
            TokenType::PipeGt => write!(f, "|>"),
            TokenType::Arrow => write!(f, "=>"),
            TokenType::LParen => write!(f, "("),
            TokenType::RParen => write!(f, ")"),
            TokenType::LBrace => write!(f, "{{"),
            TokenType::RBrace => write!(f, "}}"),
            TokenType::LBracket => write!(f, "["),
            TokenType::RBracket => write!(f, "]"),
            TokenType::Comma => write!(f, ","),
            TokenType::Colon => write!(f, ":"),
            TokenType::Semicolon => write!(f, ";"),
            TokenType::Dot => write!(f, "."),
            TokenType::PlusEq => write!(f, "+="),
            TokenType::MinusEq => write!(f, "-="),
            TokenType::StarEq => write!(f, "*="),
            TokenType::SlashEq => write!(f, "/="),
            TokenType::PercentEq => write!(f, "%="),
            TokenType::Eof => write!(f, "EOF"),
            TokenType::Newline => write!(f, "\\n"),
            TokenType::Comment(s) => write!(f, "// {}", s),
        }
    }
}

/// A token with its type and source location.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub span: Span,
    pub lexeme: String,
}

impl Token {
    pub fn new(token_type: TokenType, span: Span, lexeme: String) -> Self {
        Self { token_type, span, lexeme }
    }

    /// Creates an EOF token at the given position.
    pub fn eof(position: usize, line: usize, column: usize) -> Self {
        Self {
            token_type: TokenType::Eof,
            span: Span::new(position, position, line, column),
            lexeme: String::new(),
        }
    }
}

/// Maps string keywords to their token types.
pub fn keyword_to_token(keyword: &str) -> Option<TokenType> {
    match keyword {
        "let" => Some(TokenType::Let),
        "fn" => Some(TokenType::Fn),
        "if" => Some(TokenType::If),
        "else" => Some(TokenType::Else),
        "return" => Some(TokenType::Return),
        "loop" => Some(TokenType::Loop),
        "while" => Some(TokenType::While),
        "for" => Some(TokenType::For),
        "in" => Some(TokenType::In),
        "break" => Some(TokenType::Break),
        "continue" => Some(TokenType::Continue),
        "true" => Some(TokenType::Bool(true)),
        "false" => Some(TokenType::Bool(false)),
        "null" => Some(TokenType::Null),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keyword_mapping() {
        assert_eq!(keyword_to_token("let"), Some(TokenType::Let));
        assert_eq!(keyword_to_token("fn"), Some(TokenType::Fn));
        assert_eq!(keyword_to_token("true"), Some(TokenType::Bool(true)));
        assert_eq!(keyword_to_token("unknown"), None);
    }

    #[test]
    fn test_token_display() {
        assert_eq!(format!("{}", TokenType::Plus), "+");
        assert_eq!(format!("{}", TokenType::PipeGt), "|>");
        assert_eq!(format!("{}", TokenType::Int(42)), "Int(42)");
    }
}
