//! Zynt Abstract Syntax Tree (AST)
//!
//! Defines all node types that can appear in a Zynt program.

use crate::token::Span;

/// Root node of a Zynt program.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}

impl Program {
    pub fn new(statements: Vec<Statement>) -> Self {
        Self { statements }
    }
}

/// A statement in Zynt.
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    /// Variable declaration: `let x = expr`
    Let {
        name: String,
        value: Expression,
        span: Span,
    },
    /// Expression statement
    Expression {
        expression: Expression,
        span: Span,
    },
    /// Return statement: `return expr`
    Return {
        value: Option<Expression>,
        span: Span,
    },
    /// If statement
    If {
        condition: Expression,
        then_branch: Block,
        else_branch: Option<Block>,
        span: Span,
    },
    /// While loop
    While {
        condition: Expression,
        body: Block,
        span: Span,
    },
    /// For-in loop: `for x in iter { ... }`
    ForIn {
        variable: String,
        iterable: Expression,
        body: Block,
        span: Span,
    },
    /// Function definition
    Function {
        name: String,
        params: Vec<String>,
        body: Block,
        span: Span,
    },
    /// Break statement
    Break { span: Span },
    /// Continue statement
    Continue { span: Span },
    /// Assignment: `x = value` or `x += value`
    Assign {
        target: String,
        operator: AssignOp,
        value: Expression,
        span: Span,
    },
}

/// Assignment operators
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    /// =
    Assign,
    /// +=
    AddAssign,
    /// -=
    SubAssign,
    /// *=
    MulAssign,
    /// /=
    DivAssign,
    /// %=
    ModAssign,
}

/// A block of statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Span,
}

impl Block {
    pub fn new(statements: Vec<Statement>, span: Span) -> Self {
        Self { statements, span }
    }
}

/// An expression in Zynt.
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// Integer literal
    Int(i64, Span),
    /// Float literal
    Float(f64, Span),
    /// String literal
    String(String, Span),
    /// Boolean literal
    Bool(bool, Span),
    /// Null literal
    Null(Span),
    /// Identifier
    Ident(String, Span),
    /// Binary operation: `left op right`
    Binary {
        left: Box<Expression>,
        operator: BinaryOp,
        right: Box<Expression>,
        span: Span,
    },
    /// Unary operation: `op expr`
    Unary {
        operator: UnaryOp,
        operand: Box<Expression>,
        span: Span,
    },
    /// Function call: `func(args...)`
    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
        span: Span,
    },
    /// Pipe expression: `left |> right`
    Pipe {
        left: Box<Expression>,
        right: Box<Expression>,
        span: Span,
    },
    /// Array literal: `[a, b, c]`
    Array {
        elements: Vec<Expression>,
        span: Span,
    },
    /// Object literal: `{ key: value, ... }`
    Object {
        pairs: Vec<(String, Expression)>,
        span: Span,
    },
    /// Member access: `obj.field`
    Member {
        object: Box<Expression>,
        field: String,
        span: Span,
    },
    /// Index access: `arr[index]`
    Index {
        object: Box<Expression>,
        index: Box<Expression>,
        span: Span,
    },
    /// Lambda: `(params) => expr`
    Lambda {
        params: Vec<String>,
        body: Box<Expression>,
        span: Span,
    },
    /// Function expression: `fn(params) { body }`
    FunctionExpr {
        params: Vec<String>,
        body: Block,
        span: Span,
    },
    /// Grouped expression: `(expr)`
    Grouped {
        expression: Box<Expression>,
        span: Span,
    },
}

impl Expression {
    /// Returns the span of the expression.
    pub fn span(&self) -> Span {
        match self {
            Expression::Int(_, s) => *s,
            Expression::Float(_, s) => *s,
            Expression::String(_, s) => *s,
            Expression::Bool(_, s) => *s,
            Expression::Null(s) => *s,
            Expression::Ident(_, s) => *s,
            Expression::Binary { span, .. } => *span,
            Expression::Unary { span, .. } => *span,
            Expression::Call { span, .. } => *span,
            Expression::Pipe { span, .. } => *span,
            Expression::Array { span, .. } => *span,
            Expression::Object { span, .. } => *span,
            Expression::Member { span, .. } => *span,
            Expression::Index { span, .. } => *span,
            Expression::Lambda { span, .. } => *span,
            Expression::FunctionExpr { span, .. } => *span,
            Expression::Grouped { span, .. } => *span,
        }
    }
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,      // +
    Sub,      // -
    Mul,      // *
    Div,      // /
    Mod,      // %
    Eq,       // ==
    NotEq,    // !=
    Lt,       // <
    Gt,       // >
    LtEq,     // <=
    GtEq,     // >=
    And,      // &&
    Or,       // ||
}

impl BinaryOp {
    /// Returns the precedence of the operator (higher = binds tighter).
    pub fn precedence(&self) -> u8 {
        match self {
            BinaryOp::Or => 1,
            BinaryOp::And => 2,
            BinaryOp::Eq | BinaryOp::NotEq => 3,
            BinaryOp::Lt | BinaryOp::Gt | BinaryOp::LtEq | BinaryOp::GtEq => 4,
            BinaryOp::Add | BinaryOp::Sub => 5,
            BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => 6,
        }
    }
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,  // -
    Not,  // !
}
