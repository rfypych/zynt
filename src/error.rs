//! Zynt Error Types
//!
//! Unified error handling for the Zynt runtime.

use crate::token::Span;
use std::fmt;

/// All possible errors in the Zynt runtime.
#[derive(Debug, Clone)]
pub enum ZyntError {
    /// Lexer error
    Lexer { message: String, span: Span },
    /// Parser error
    Parse { message: String, span: Span },
    /// Runtime error
    Runtime { message: String, span: Option<Span> },
    /// Type error
    Type { expected: String, got: String, span: Option<Span> },
    /// Undefined variable
    Undefined { name: String, span: Option<Span> },
    /// Division by zero
    DivisionByZero { span: Option<Span> },
    /// Index out of bounds
    IndexOutOfBounds { index: i64, length: usize, span: Option<Span> },
    /// Security violation (sandbox breach attempt)
    SecurityViolation { message: String },
}

impl fmt::Display for ZyntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZyntError::Lexer { message, span } => {
                write!(f, "LexerError at {}:{}: {}", span.line, span.column, message)
            }
            ZyntError::Parse { message, span } => {
                write!(f, "ParseError at {}:{}: {}", span.line, span.column, message)
            }
            ZyntError::Runtime { message, span } => {
                if let Some(s) = span {
                    write!(f, "RuntimeError at {}:{}: {}", s.line, s.column, message)
                } else {
                    write!(f, "RuntimeError: {}", message)
                }
            }
            ZyntError::Type { expected, got, span } => {
                if let Some(s) = span {
                    write!(f, "TypeError at {}:{}: expected {}, got {}", s.line, s.column, expected, got)
                } else {
                    write!(f, "TypeError: expected {}, got {}", expected, got)
                }
            }
            ZyntError::Undefined { name, span } => {
                if let Some(s) = span {
                    write!(f, "UndefinedError at {}:{}: '{}' is not defined", s.line, s.column, name)
                } else {
                    write!(f, "UndefinedError: '{}' is not defined", name)
                }
            }
            ZyntError::DivisionByZero { span } => {
                if let Some(s) = span {
                    write!(f, "DivisionByZero at {}:{}", s.line, s.column)
                } else {
                    write!(f, "DivisionByZero")
                }
            }
            ZyntError::IndexOutOfBounds { index, length, span } => {
                if let Some(s) = span {
                    write!(f, "IndexOutOfBounds at {}:{}: index {} out of bounds for length {}", s.line, s.column, index, length)
                } else {
                    write!(f, "IndexOutOfBounds: index {} out of bounds for length {}", index, length)
                }
            }
            ZyntError::SecurityViolation { message } => {
                write!(f, "SecurityViolation: {}", message)
            }
        }
    }
}

impl ZyntError {
    /// Returns the span of the error, if available.
    pub fn span(&self) -> Option<&Span> {
        match self {
            ZyntError::Lexer { span, .. } => Some(span),
            ZyntError::Parse { span, .. } => Some(span),
            ZyntError::Runtime { span, .. } => span.as_ref(),
            ZyntError::Type { span, .. } => span.as_ref(),
            ZyntError::Undefined { span, .. } => span.as_ref(),
            ZyntError::DivisionByZero { span } => span.as_ref(),
            ZyntError::IndexOutOfBounds { span, .. } => span.as_ref(),
            ZyntError::SecurityViolation { .. } => None,
        }
    }

    /// Formats the error with source code context, showing the offending line
    /// with a caret pointer to the error location.
    ///
    /// Example output:
    /// ```text
    /// RuntimeError at 5:12: undefined variable 'x'
    ///   |
    /// 5 | let y = x + 1
    ///   |         ^
    /// ```
    pub fn format_with_source(&self, source: &str) -> String {
        let base_message = self.to_string();
        
        let Some(span) = self.span() else {
            return base_message;
        };

        let lines: Vec<&str> = source.lines().collect();
        let line_idx = span.line.saturating_sub(1) as usize;
        
        if line_idx >= lines.len() {
            return base_message;
        }

        let source_line = lines[line_idx];
        let line_num = span.line.to_string();
        let padding = line_num.len();
        
        // Calculate caret position (1-indexed column to 0-indexed offset)
        let caret_pos = (span.column.saturating_sub(1)) as usize;
        let caret_pos = caret_pos.min(source_line.len());
        
        // Build the formatted output
        let gutter = " ".repeat(padding);
        let caret_line = " ".repeat(caret_pos) + "^";
        
        format!(
            "{}\n{}|\n{} | {}\n{}| {}",
            base_message,
            gutter,
            line_num,
            source_line,
            gutter,
            caret_line
        )
    }
}

impl std::error::Error for ZyntError {}

/// Converts lexer errors to ZyntError.
impl From<crate::lexer::LexerError> for ZyntError {
    fn from(err: crate::lexer::LexerError) -> Self {
        ZyntError::Lexer {
            message: err.message,
            span: err.span,
        }
    }
}

/// Converts parser errors to ZyntError.
impl From<crate::parser::ParseError> for ZyntError {
    fn from(err: crate::parser::ParseError) -> Self {
        ZyntError::Parse {
            message: err.message,
            span: err.span,
        }
    }
}

/// Structured JSON output for machine consumption.
#[derive(Debug, Clone)]
pub struct ZyntOutput {
    pub success: bool,
    pub value: Option<String>,
    pub error: Option<ZyntError>,
}

impl ZyntOutput {
    pub fn ok(value: impl Into<String>) -> Self {
        Self {
            success: true,
            value: Some(value.into()),
            error: None,
        }
    }

    pub fn err(error: ZyntError) -> Self {
        Self {
            success: false,
            value: None,
            error: Some(error),
        }
    }

    /// Converts to JSON string for machine consumption.
    pub fn to_json(&self) -> String {
        if self.success {
            format!(
                r#"{{"success":true,"value":{}}}"#,
                self.value.as_ref().map(|v| format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))).unwrap_or_else(|| "null".to_string())
            )
        } else {
            let err_msg = self.error.as_ref().map(|e| e.to_string()).unwrap_or_default();
            format!(
                r#"{{"success":false,"error":"{}"}}"#,
                err_msg.replace('\\', "\\\\").replace('"', "\\\"")
            )
        }
    }
}
