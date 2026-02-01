//! Zynt Lexer
//!
//! Converts source code into a stream of tokens.
//! Designed for efficiency and clear error reporting.

use crate::token::{keyword_to_token, Span, Token, TokenType};

/// Zynt lexer error type.
#[derive(Debug, Clone, PartialEq)]
pub struct LexerError {
    pub message: String,
    pub span: Span,
}

impl LexerError {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }
}

/// The Zynt Lexer.
pub struct Lexer {
    source: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    /// Creates a new lexer from source code.
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    /// Tokenizes the entire source, returning all tokens or the first error.
    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token()?;
            let is_eof = token.token_type == TokenType::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        Ok(tokens)
    }

    /// Returns the next token from the source.
    pub fn next_token(&mut self) -> Result<Token, LexerError> {
        self.skip_whitespace();

        if self.is_at_end() {
            return Ok(Token::eof(self.position, self.line, self.column));
        }

        let start = self.position;
        let start_line = self.line;
        let start_column = self.column;
        let ch = self.advance();

        let token_type = match ch {
            // Single-char tokens
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            '{' => TokenType::LBrace,
            '}' => TokenType::RBrace,
            '[' => TokenType::LBracket,
            ']' => TokenType::RBracket,
            ',' => TokenType::Comma,
            ':' => TokenType::Colon,
            ';' => TokenType::Semicolon,
            '.' => TokenType::Dot,
            '+' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::PlusEq
                } else {
                    TokenType::Plus
                }
            }
            '-' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::MinusEq
                } else {
                    TokenType::Minus
                }
            }
            '*' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::StarEq
                } else {
                    TokenType::Star
                }
            }
            '%' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::PercentEq
                } else {
                    TokenType::Percent
                }
            }

            // Multi-char operators
            '/' => {
                if self.peek() == Some('/') {
                    self.advance();
                    let comment = self.read_until_newline();
                    TokenType::Comment(comment)
                } else if self.peek() == Some('=') {
                    self.advance();
                    TokenType::SlashEq
                } else {
                    TokenType::Slash
                }
            }
            '=' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::EqEq
                } else if self.peek() == Some('>') {
                    self.advance();
                    TokenType::Arrow
                } else {
                    TokenType::Eq
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::BangEq
                } else {
                    TokenType::Bang
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::LtEq
                } else {
                    TokenType::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenType::GtEq
                } else {
                    TokenType::Gt
                }
            }
            '&' => {
                if self.peek() == Some('&') {
                    self.advance();
                    TokenType::And
                } else {
                    return Err(LexerError::new(
                        "Expected '&&' for logical AND",
                        Span::new(start, self.position, start_line, start_column),
                    ));
                }
            }
            '|' => {
                if self.peek() == Some('|') {
                    self.advance();
                    TokenType::Or
                } else if self.peek() == Some('>') {
                    self.advance();
                    TokenType::PipeGt
                } else {
                    TokenType::Pipe
                }
            }

            // String literals
            '"' => self.read_string(start, start_line, start_column)?,

            // Newlines (significant in some contexts)
            '\n' => {
                self.line += 1;
                self.column = 1;
                TokenType::Newline
            }

            // Numbers or identifiers
            c if c.is_ascii_digit() => self.read_number(c, start, start_line, start_column)?,
            c if c.is_alphabetic() || c == '_' => {
                self.read_identifier(c, start, start_line, start_column)
            }

            _ => {
                return Err(LexerError::new(
                    format!("Unexpected character: '{}'", ch),
                    Span::new(start, self.position, start_line, start_column),
                ));
            }
        };

        let lexeme: String = self.source[start..self.position].iter().collect();
        let span = Span::new(start, self.position, start_line, start_column);

        Ok(Token::new(token_type, span, lexeme))
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.source.len()
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) -> char {
        let ch = self.source[self.position];
        self.position += 1;
        if ch != '\n' {
            self.column += 1;
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            match ch {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn read_until_newline(&mut self) -> String {
        let mut result = String::new();
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            result.push(self.advance());
        }
        result.trim().to_string()
    }

    fn read_string(
        &mut self,
        start: usize,
        start_line: usize,
        start_column: usize,
    ) -> Result<TokenType, LexerError> {
        let mut value = String::new();

        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                return Ok(TokenType::String(value));
            }
            if ch == '\n' {
                return Err(LexerError::new(
                    "Unterminated string literal",
                    Span::new(start, self.position, start_line, start_column),
                ));
            }
            if ch == '\\' {
                self.advance();
                if let Some(escape) = self.peek() {
                    let escaped = match escape {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        '"' => '"',
                        '\\' => '\\',
                        _ => {
                            return Err(LexerError::new(
                                format!("Unknown escape sequence: \\{}", escape),
                                Span::new(start, self.position, start_line, start_column),
                            ));
                        }
                    };
                    self.advance();
                    value.push(escaped);
                }
            } else {
                value.push(self.advance());
            }
        }

        Err(LexerError::new(
            "Unterminated string literal",
            Span::new(start, self.position, start_line, start_column),
        ))
    }

    fn read_number(
        &mut self,
        first: char,
        start: usize,
        start_line: usize,
        start_column: usize,
    ) -> Result<TokenType, LexerError> {
        let mut number = String::from(first);
        let mut is_float = false;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                number.push(self.advance());
            } else if ch == '.' && !is_float {
                // Look ahead to distinguish from method calls
                let next_pos = self.position + 1;
                if next_pos < self.source.len() && self.source[next_pos].is_ascii_digit() {
                    is_float = true;
                    number.push(self.advance());
                } else {
                    break;
                }
            } else if ch == '_' {
                // Allow underscores in numbers (e.g., 1_000_000)
                self.advance();
            } else {
                break;
            }
        }

        if is_float {
            number
                .parse::<f64>()
                .map(TokenType::Float)
                .map_err(|_| {
                    LexerError::new(
                        format!("Invalid float: {}", number),
                        Span::new(start, self.position, start_line, start_column),
                    )
                })
        } else {
            number
                .parse::<i64>()
                .map(TokenType::Int)
                .map_err(|_| {
                    LexerError::new(
                        format!("Invalid integer: {}", number),
                        Span::new(start, self.position, start_line, start_column),
                    )
                })
        }
    }

    fn read_identifier(
        &mut self,
        first: char,
        _start: usize,
        _start_line: usize,
        _start_column: usize,
    ) -> TokenType {
        let mut ident = String::from(first);

        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(self.advance());
            } else {
                break;
            }
        }

        // Check if it's a keyword
        keyword_to_token(&ident).unwrap_or(TokenType::Ident(ident))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokens() {
        let mut lexer = Lexer::new("+ - * /");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert_eq!(tokens.len(), 5); // 4 operators + EOF
        assert_eq!(tokens[0].token_type, TokenType::Plus);
        assert_eq!(tokens[1].token_type, TokenType::Minus);
        assert_eq!(tokens[2].token_type, TokenType::Star);
        assert_eq!(tokens[3].token_type, TokenType::Slash);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("42 3.14 1_000");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert_eq!(tokens[0].token_type, TokenType::Int(42));
        assert_eq!(tokens[1].token_type, TokenType::Float(3.14));
        assert_eq!(tokens[2].token_type, TokenType::Int(1000));
    }

    #[test]
    fn test_keywords_and_identifiers() {
        let mut lexer = Lexer::new("let x = 5");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert_eq!(tokens[0].token_type, TokenType::Let);
        assert_eq!(tokens[1].token_type, TokenType::Ident("x".to_string()));
        assert_eq!(tokens[2].token_type, TokenType::Eq);
        assert_eq!(tokens[3].token_type, TokenType::Int(5));
    }

    #[test]
    fn test_pipe_operator() {
        let mut lexer = Lexer::new("data |> filter");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert_eq!(tokens[0].token_type, TokenType::Ident("data".to_string()));
        assert_eq!(tokens[1].token_type, TokenType::PipeGt);
        assert_eq!(tokens[2].token_type, TokenType::Ident("filter".to_string()));
    }

    #[test]
    fn test_string_literal() {
        let mut lexer = Lexer::new("\"hello world\"");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert_eq!(
            tokens[0].token_type,
            TokenType::String("hello world".to_string())
        );
    }
}
