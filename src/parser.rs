//! Zynt Parser
//!
//! Converts a token stream into an Abstract Syntax Tree (AST).
//! Uses recursive descent with Pratt parsing for expressions.

use crate::ast::{AssignOp, BinaryOp, Block, Expression, Program, Statement, UnaryOp};
use crate::token::{Span, Token, TokenType};

/// Parser error type.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl ParseError {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }
}

/// The Zynt Parser.
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    /// Creates a new parser from a token stream.
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, position: 0 }
    }

    /// Parses the entire program.
    pub fn parse(&mut self) -> Result<Program, ParseError> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            // Skip newlines between statements
            self.skip_newlines();
            if self.is_at_end() {
                break;
            }
            statements.push(self.parse_statement()?);
        }

        Ok(Program::new(statements))
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        self.skip_newlines();

        match self.peek_type() {
            Some(TokenType::Let) => self.parse_let(),
            Some(TokenType::Fn) => self.parse_function(),
            Some(TokenType::Return) => self.parse_return(),
            Some(TokenType::If) => self.parse_if(),
            Some(TokenType::While) => self.parse_while(),
            Some(TokenType::For) => self.parse_for(),
            Some(TokenType::Break) => self.parse_break(),
            Some(TokenType::Continue) => self.parse_continue(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'let'

        let name = self.expect_ident("Expected variable name after 'let'")?;
        self.expect(TokenType::Eq, "Expected '=' after variable name")?;
        let value = self.parse_expression()?;

        let span = Span::new(
            start_span.start,
            value.span().end,
            start_span.line,
            start_span.column,
        );

        Ok(Statement::Let { name, value, span })
    }

    fn parse_function(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'fn'

        let name = self.expect_ident("Expected function name after 'fn'")?;
        self.expect(TokenType::LParen, "Expected '(' after function name")?;

        let mut params = Vec::new();
        if !self.check(TokenType::RParen) {
            loop {
                params.push(self.expect_ident("Expected parameter name")?);
                if !self.match_token(TokenType::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenType::RParen, "Expected ')' after parameters")?;

        let body = self.parse_block()?;

        let span = Span::new(
            start_span.start,
            body.span.end,
            start_span.line,
            start_span.column,
        );

        Ok(Statement::Function {
            name,
            params,
            body,
            span,
        })
    }

    fn parse_return(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'return'

        let value = if self.check(TokenType::Newline) || self.check(TokenType::RBrace) || self.is_at_end() {
            None
        } else {
            Some(self.parse_expression()?)
        };

        let end = value.as_ref().map(|v| v.span().end).unwrap_or(start_span.end);
        let span = Span::new(start_span.start, end, start_span.line, start_span.column);

        Ok(Statement::Return { value, span })
    }

    fn parse_if(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'if'

        let condition = self.parse_expression()?;
        let then_branch = self.parse_block()?;

        let else_branch = if self.match_token(TokenType::Else) {
            Some(self.parse_block()?)
        } else {
            None
        };

        let end = else_branch
            .as_ref()
            .map(|b| b.span.end)
            .unwrap_or(then_branch.span.end);
        let span = Span::new(start_span.start, end, start_span.line, start_span.column);

        Ok(Statement::If {
            condition,
            then_branch,
            else_branch,
            span,
        })
    }

    fn parse_while(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'while'

        let condition = self.parse_expression()?;
        let body = self.parse_block()?;

        let span = Span::new(
            start_span.start,
            body.span.end,
            start_span.line,
            start_span.column,
        );

        Ok(Statement::While {
            condition,
            body,
            span,
        })
    }

    fn parse_for(&mut self) -> Result<Statement, ParseError> {
        let start_span = self.advance().span; // consume 'for'

        let variable = self.expect_ident("Expected variable name after 'for'")?;
        self.expect(TokenType::In, "Expected 'in' after variable")?;
        let iterable = self.parse_expression()?;
        let body = self.parse_block()?;

        let span = Span::new(
            start_span.start,
            body.span.end,
            start_span.line,
            start_span.column,
        );

        Ok(Statement::ForIn {
            variable,
            iterable,
            body,
            span,
        })
    }

    fn parse_break(&mut self) -> Result<Statement, ParseError> {
        let span = self.advance().span;
        Ok(Statement::Break { span })
    }

    fn parse_continue(&mut self) -> Result<Statement, ParseError> {
        let span = self.advance().span;
        Ok(Statement::Continue { span })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expression = self.parse_expression()?;
        
        // Check if this is an assignment (identifier followed by = or +=, etc.)
        if let Expression::Ident(name, ident_span) = &expression {
            let assign_op = match self.peek_type() {
                Some(TokenType::Eq) => Some(AssignOp::Assign),
                Some(TokenType::PlusEq) => Some(AssignOp::AddAssign),
                Some(TokenType::MinusEq) => Some(AssignOp::SubAssign),
                Some(TokenType::StarEq) => Some(AssignOp::MulAssign),
                Some(TokenType::SlashEq) => Some(AssignOp::DivAssign),
                Some(TokenType::PercentEq) => Some(AssignOp::ModAssign),
                _ => None,
            };
            
            if let Some(op) = assign_op {
                self.advance(); // consume the operator
                let value = self.parse_expression()?;
                let span = Span::new(
                    ident_span.start,
                    value.span().end,
                    ident_span.line,
                    ident_span.column,
                );
                return Ok(Statement::Assign {
                    target: name.clone(),
                    operator: op,
                    value,
                    span,
                });
            }
        }
        
        let span = expression.span();
        Ok(Statement::Expression { expression, span })
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.skip_newlines();
        let start = self.expect(TokenType::LBrace, "Expected '{'")?;

        let mut statements = Vec::new();
        self.skip_newlines();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
            self.skip_newlines();
        }

        let end = self.expect(TokenType::RBrace, "Expected '}'")?;

        Ok(Block::new(
            statements,
            Span::new(start.start, end.end, start.line, start.column),
        ))
    }

    /// Parse expression using Pratt parsing (precedence climbing).
    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.parse_pipe()
    }

    fn parse_pipe(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_or()?;

        while self.match_token(TokenType::PipeGt) {
            let right = self.parse_or()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Pipe {
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_or(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_and()?;

        while self.match_token(TokenType::Or) {
            let right = self.parse_and()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOp::Or,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_equality()?;

        while self.match_token(TokenType::And) {
            let right = self.parse_equality()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOp::And,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_comparison()?;

        loop {
            let op = if self.match_token(TokenType::EqEq) {
                BinaryOp::Eq
            } else if self.match_token(TokenType::BangEq) {
                BinaryOp::NotEq
            } else {
                break;
            };

            let right = self.parse_comparison()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_term()?;

        loop {
            let op = if self.match_token(TokenType::Lt) {
                BinaryOp::Lt
            } else if self.match_token(TokenType::Gt) {
                BinaryOp::Gt
            } else if self.match_token(TokenType::LtEq) {
                BinaryOp::LtEq
            } else if self.match_token(TokenType::GtEq) {
                BinaryOp::GtEq
            } else {
                break;
            };

            let right = self.parse_term()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_factor()?;

        loop {
            let op = if self.match_token(TokenType::Plus) {
                BinaryOp::Add
            } else if self.match_token(TokenType::Minus) {
                BinaryOp::Sub
            } else {
                break;
            };

            let right = self.parse_factor()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_unary()?;

        loop {
            let op = if self.match_token(TokenType::Star) {
                BinaryOp::Mul
            } else if self.match_token(TokenType::Slash) {
                BinaryOp::Div
            } else if self.match_token(TokenType::Percent) {
                BinaryOp::Mod
            } else {
                break;
            };

            let right = self.parse_unary()?;
            let span = Span::new(
                left.span().start,
                right.span().end,
                left.span().line,
                left.span().column,
            );
            left = Expression::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, ParseError> {
        if self.match_token(TokenType::Minus) {
            let start_span = self.previous().span;
            let operand = self.parse_unary()?;
            let span = Span::new(
                start_span.start,
                operand.span().end,
                start_span.line,
                start_span.column,
            );
            return Ok(Expression::Unary {
                operator: UnaryOp::Neg,
                operand: Box::new(operand),
                span,
            });
        }

        if self.match_token(TokenType::Bang) {
            let start_span = self.previous().span;
            let operand = self.parse_unary()?;
            let span = Span::new(
                start_span.start,
                operand.span().end,
                start_span.line,
                start_span.column,
            );
            return Ok(Expression::Unary {
                operator: UnaryOp::Not,
                operand: Box::new(operand),
                span,
            });
        }

        self.parse_call()
    }

    fn parse_call(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(TokenType::LParen) {
                expr = self.finish_call(expr)?;
            } else if self.match_token(TokenType::Dot) {
                let field = self.expect_ident("Expected property name after '.'")?;
                let span = Span::new(
                    expr.span().start,
                    self.previous().span.end,
                    expr.span().line,
                    expr.span().column,
                );
                expr = Expression::Member {
                    object: Box::new(expr),
                    field,
                    span,
                };
            } else if self.match_token(TokenType::LBracket) {
                let index = self.parse_expression()?;
                let end = self.expect(TokenType::RBracket, "Expected ']' after index")?;
                let span = Span::new(
                    expr.span().start,
                    end.end,
                    expr.span().line,
                    expr.span().column,
                );
                expr = Expression::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                    span,
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn finish_call(&mut self, callee: Expression) -> Result<Expression, ParseError> {
        let mut arguments = Vec::new();

        if !self.check(TokenType::RParen) {
            loop {
                arguments.push(self.parse_expression()?);
                if !self.match_token(TokenType::Comma) {
                    break;
                }
            }
        }

        let end = self.expect(TokenType::RParen, "Expected ')' after arguments")?;
        let span = Span::new(
            callee.span().start,
            end.end,
            callee.span().line,
            callee.span().column,
        );

        Ok(Expression::Call {
            callee: Box::new(callee),
            arguments,
            span,
        })
    }

    fn parse_primary(&mut self) -> Result<Expression, ParseError> {
        let token = self.advance();

        match &token.token_type {
            TokenType::Int(n) => Ok(Expression::Int(*n, token.span)),
            TokenType::Float(n) => Ok(Expression::Float(*n, token.span)),
            TokenType::String(s) => Ok(Expression::String(s.clone(), token.span)),
            TokenType::Bool(b) => Ok(Expression::Bool(*b, token.span)),
            TokenType::Null => Ok(Expression::Null(token.span)),
            TokenType::Ident(name) => {
                // Check for lambda: (params) => expr
                // This is handled at call site, so just return ident
                Ok(Expression::Ident(name.clone(), token.span))
            }
            TokenType::LParen => {
                // Could be grouping or lambda params
                let expr = self.parse_expression()?;
                let end = self.expect(TokenType::RParen, "Expected ')' after expression")?;
                let span = Span::new(token.span.start, end.end, token.span.line, token.span.column);
                Ok(Expression::Grouped {
                    expression: Box::new(expr),
                    span,
                })
            }
            TokenType::LBracket => {
                // Array literal
                let mut elements = Vec::new();
                if !self.check(TokenType::RBracket) {
                    loop {
                        elements.push(self.parse_expression()?);
                        if !self.match_token(TokenType::Comma) {
                            break;
                        }
                    }
                }
                let end = self.expect(TokenType::RBracket, "Expected ']' after array elements")?;
                let span = Span::new(token.span.start, end.end, token.span.line, token.span.column);
                Ok(Expression::Array { elements, span })
            }
            TokenType::LBrace => {
                // Object literal
                let mut pairs = Vec::new();
                if !self.check(TokenType::RBrace) {
                    loop {
                        let key = self.expect_ident("Expected property name")?;
                        self.expect(TokenType::Colon, "Expected ':' after property name")?;
                        let value = self.parse_expression()?;
                        pairs.push((key, value));
                        if !self.match_token(TokenType::Comma) {
                            break;
                        }
                    }
                }
                let end = self.expect(TokenType::RBrace, "Expected '}' after object")?;
                let span = Span::new(token.span.start, end.end, token.span.line, token.span.column);
                Ok(Expression::Object { pairs, span })
            }
            TokenType::Fn => {
                // Anonymous function expression: fn(params) { body }
                self.expect(TokenType::LParen, "Expected '(' after 'fn'")?;
                let mut params = Vec::new();
                if !self.check(TokenType::RParen) {
                    loop {
                        params.push(self.expect_ident("Expected parameter name")?);
                        if !self.match_token(TokenType::Comma) {
                            break;
                        }
                    }
                }
                self.expect(TokenType::RParen, "Expected ')' after parameters")?;
                let body = self.parse_block()?;
                let end_span = body.span;
                let span = Span::new(token.span.start, end_span.end, token.span.line, token.span.column);
                
                Ok(Expression::FunctionExpr {
                    params,
                    body,
                    span,
                })
            }
            _ => Err(ParseError::new(
                format!("Unexpected token: {:?}", token.token_type),
                token.span,
            )),
        }
    }

    // Helper methods

    fn is_at_end(&self) -> bool {
        matches!(self.peek_type(), Some(TokenType::Eof) | None)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn peek_type(&self) -> Option<&TokenType> {
        self.peek().map(|t| &t.token_type)
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.position - 1]
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.position += 1;
        }
        self.tokens[self.position - 1].clone()
    }

    fn check(&self, token_type: TokenType) -> bool {
        self.peek_type() == Some(&token_type)
    }

    fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token_type: TokenType, message: &str) -> Result<Span, ParseError> {
        if self.check(token_type.clone()) {
            Ok(self.advance().span)
        } else {
            let span = self.peek().map(|t| t.span).unwrap_or(Span::new(0, 0, 0, 0));
            Err(ParseError::new(message, span))
        }
    }

    fn expect_ident(&mut self, message: &str) -> Result<String, ParseError> {
        match self.peek_type().cloned() {
            Some(TokenType::Ident(name)) => {
                self.advance();
                Ok(name)
            }
            _ => {
                let span = self.peek().map(|t| t.span).unwrap_or(Span::new(0, 0, 0, 0));
                Err(ParseError::new(message, span))
            }
        }
    }

    fn skip_newlines(&mut self) {
        loop {
            match self.peek_type() {
                Some(TokenType::Newline) => { self.advance(); }
                Some(TokenType::Comment(_)) => { self.advance(); }
                _ => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(source: &str) -> Result<Program, ParseError> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().expect("Lexer failed");
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_let_statement() {
        let program = parse("let x = 42").expect("Parse failed");
        assert_eq!(program.statements.len(), 1);
        match &program.statements[0] {
            Statement::Let { name, .. } => assert_eq!(name, "x"),
            _ => panic!("Expected Let statement"),
        }
    }

    #[test]
    fn test_binary_expression() {
        let program = parse("1 + 2 * 3").expect("Parse failed");
        assert_eq!(program.statements.len(), 1);
    }

    #[test]
    fn test_function_definition() {
        let program = parse("fn add(a, b) { return a + b }").expect("Parse failed");
        assert_eq!(program.statements.len(), 1);
        match &program.statements[0] {
            Statement::Function { name, params, .. } => {
                assert_eq!(name, "add");
                assert_eq!(params.len(), 2);
            }
            _ => panic!("Expected Function statement"),
        }
    }

    #[test]
    fn test_pipe_operator() {
        let program = parse("data |> filter |> map").expect("Parse failed");
        assert_eq!(program.statements.len(), 1);
    }
}
