//! Zynt: The AI-Native Programming Language
//!
//! A sandboxed, token-efficient runtime designed for AI agents.
//!
//! # Integration Examples
//!
//! ## Basic Execution
//! ```rust
//! use zynt::run;
//! let result = run("1 + 2").unwrap();
//! println!("{}", result); // 3
//! ```
//!
//! ## With Context Injection
//! ```rust
//! use zynt::{Runtime, Value};
//! let mut rt = Runtime::new();
//! rt.inject("user_name", Value::String("Alice".into()));
//! rt.inject("balance", Value::Float(100.50));
//! let result = rt.run("print(user_name, balance)").unwrap();
//! ```
//!
//! ## JSON API (for IPC/REST)
//! ```rust
//! use zynt::run_json;
//! let json = run_json("map([1,2,3], fn(x) { return x * 2 })");
//! // {"status":"ok","value":[2,4,6]}
//! ```

pub mod ast;
pub mod error;
pub mod evaluator;
pub mod lexer;
pub mod parser;
pub mod stdlib;
pub mod token;
pub mod value;

pub use error::{ZyntError, ZyntOutput};
pub use evaluator::Evaluator;
pub use lexer::Lexer;
pub use parser::Parser;
pub use value::Value;

use std::collections::HashMap;

/// A high-level runtime for embedding Zynt in applications.
///
/// Supports variable injection, custom functions, and execution limits.
pub struct Runtime {
    evaluator: Evaluator,
    /// Captured output from print() calls
    output: Vec<String>,
}

impl Runtime {
    /// Creates a new Zynt runtime with default settings.
    pub fn new() -> Self {
        Self {
            evaluator: Evaluator::new(),
            output: Vec::new(),
        }
    }

    /// Injects a value into the runtime's global scope.
    ///
    /// # Example
    /// ```rust
    /// use zynt::{Runtime, Value};
    /// let mut rt = Runtime::new();
    /// rt.inject("api_key", Value::String("sk-xxx".into()));
    /// rt.inject("max_tokens", Value::Int(1000));
    /// ```
    pub fn inject(&mut self, name: &str, value: Value) {
        self.evaluator.define(name.to_string(), value);
    }

    /// Injects multiple values from a HashMap.
    pub fn inject_context(&mut self, context: HashMap<String, Value>) {
        for (name, value) in context {
            self.evaluator.define(name, value);
        }
    }

    /// Injects a JSON object as context variables.
    ///
    /// # Example
    /// ```rust,ignore
    /// use zynt::Runtime;
    /// let mut rt = Runtime::new();
    /// rt.inject_json(r#"{"name": "Alice", "age": 30}"#).unwrap();
    /// ```
    pub fn inject_json(&mut self, json: &str) -> Result<(), ZyntError> {
        // Parse JSON and inject as variables using json_parse builtin
        let code = format!("json_parse(\"{}\")", json.replace('"', "\\\""));
        let tokens = Lexer::new(&code).tokenize()?;
        let program = Parser::new(tokens).parse()?;
        let value = self.evaluator.eval(&program)?;
        
        // If it's an object, inject each key as a variable
        if let Value::Object(map) = value {
            let borrowed = map.borrow();
            for (key, val) in borrowed.iter() {
                self.evaluator.define(key.clone(), val.clone());
            }
        }
        Ok(())
    }

    /// Executes Zynt source code and returns the result.
    pub fn run(&mut self, source: &str) -> Result<Value, ZyntError> {
        let tokens = Lexer::new(source).tokenize()?;
        let program = Parser::new(tokens).parse()?;
        self.evaluator.eval(&program)
    }

    /// Executes and returns JSON output.
    pub fn run_json(&mut self, source: &str) -> String {
        match self.run(source) {
            Ok(value) => ZyntOutput::ok(value.to_json()).to_json(),
            Err(err) => ZyntOutput::err(err).to_json(),
        }
    }

    /// Gets captured print output.
    pub fn get_output(&self) -> &[String] {
        &self.output
    }

    /// Clears the runtime state for reuse.
    pub fn reset(&mut self) {
        self.evaluator = Evaluator::new();
        self.output.clear();
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

/// Executes Zynt source code and returns the result.
pub fn run(source: &str) -> Result<Value, ZyntError> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let program = parser.parse()?;
    let mut evaluator = Evaluator::new();
    evaluator.eval(&program)
}

/// Executes Zynt source code and returns a machine-readable output.
pub fn run_json(source: &str) -> String {
    match run(source) {
        Ok(value) => ZyntOutput::ok(value.to_json()).to_json(),
        Err(err) => ZyntOutput::err(err).to_json(),
    }
}

/// Parses source code into AST without executing.
pub fn parse(source: &str) -> Result<ast::Program, ZyntError> {
    let tokens = Lexer::new(source).tokenize()?;
    Ok(Parser::new(tokens).parse()?)
}

/// Validates source code syntax without executing.
pub fn validate(source: &str) -> Result<(), ZyntError> {
    parse(source)?;
    Ok(())
}
