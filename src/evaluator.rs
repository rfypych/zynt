//! Zynt Evaluator (Interpreter)
//!
//! Executes the Zynt AST and produces runtime values.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::{AssignOp, BinaryOp, Block, Expression, Program, Statement, UnaryOp};
use crate::error::ZyntError;
use crate::stdlib;
use crate::value::{Environment, Value};

/// The Zynt Evaluator.
pub struct Evaluator {
    env: Rc<RefCell<Environment>>,
    /// Maximum recursion depth (sandbox constraint)
    max_depth: usize,
    current_depth: usize,
}

impl Evaluator {
    /// Creates a new evaluator with standard builtins.
    pub fn new() -> Self {
        let env = Rc::new(RefCell::new(Environment::new()));
        
        // Register core built-in functions
        {
            let mut e = env.borrow_mut();
            e.define("print".to_string(), Value::Builtin("print".to_string(), builtin_print));
            e.define("len".to_string(), Value::Builtin("len".to_string(), builtin_len));
            e.define("type".to_string(), Value::Builtin("type".to_string(), builtin_type));
            e.define("range".to_string(), Value::Builtin("range".to_string(), builtin_range));
            e.define("push".to_string(), Value::Builtin("push".to_string(), builtin_push));
            e.define("pop".to_string(), Value::Builtin("pop".to_string(), builtin_pop));
            e.define("str".to_string(), Value::Builtin("str".to_string(), builtin_str));
            e.define("int".to_string(), Value::Builtin("int".to_string(), builtin_int));
            e.define("float".to_string(), Value::Builtin("float".to_string(), builtin_float));
            
            // Register stdlib functions
            stdlib::register_stdlib(&mut |name, value| {
                e.define(name, value);
            });
        }
        
        Self {
            env,
            max_depth: 1000,
            current_depth: 0,
        }
    }

    /// Defines a variable in the global scope.
    /// Used for context injection when embedding Zynt.
    pub fn define(&mut self, name: String, value: Value) {
        self.env.borrow_mut().define(name, value);
    }

    /// Gets a value from the current scope.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.env.borrow().get(name)
    }

    /// Evaluates a complete program.
    pub fn eval(&mut self, program: &Program) -> Result<Value, ZyntError> {
        let mut result = Value::Null;
        
        for statement in &program.statements {
            result = self.eval_statement(statement)?;
            
            // Handle early returns at top level
            if let Value::Return(v) = result {
                return Ok(*v);
            }
        }
        
        Ok(result)
    }

    fn eval_statement(&mut self, stmt: &Statement) -> Result<Value, ZyntError> {
        match stmt {
            Statement::Let { name, value, span: _span } => {
                let val = self.eval_expression(value)?;
                self.env.borrow_mut().define(name.clone(), val);
                Ok(Value::Null)
            }
            
            Statement::Expression { expression, .. } => {
                self.eval_expression(expression)
            }
            
            Statement::Return { value, span: _span } => {
                let val = match value {
                    Some(expr) => self.eval_expression(expr)?,
                    None => Value::Null,
                };
                Ok(Value::Return(Box::new(val)))
            }
            
            Statement::If { condition, then_branch, else_branch, .. } => {
                let cond = self.eval_expression(condition)?;
                if cond.is_truthy() {
                    self.eval_block(then_branch)
                } else if let Some(else_block) = else_branch {
                    self.eval_block(else_block)
                } else {
                    Ok(Value::Null)
                }
            }
            
            Statement::While { condition, body, .. } => {
                loop {
                    let cond = self.eval_expression(condition)?;
                    if !cond.is_truthy() {
                        break;
                    }
                    
                    let result = self.eval_block(body)?;
                    match result {
                        Value::Return(_) => return Ok(result),
                        Value::Break => break,
                        Value::Continue => continue,
                        _ => {}
                    }
                }
                Ok(Value::Null)
            }
            
            Statement::ForIn { variable, iterable, body, span } => {
                let iter_val = self.eval_expression(iterable)?;
                
                let items = match iter_val {
                    Value::Array(arr) => arr.borrow().clone(),
                    Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
                    _ => return Err(ZyntError::Type {
                        expected: "array or string".to_string(),
                        got: iter_val.type_name().to_string(),
                        span: Some(*span),
                    }),
                };
                
                for item in items {
                    self.env.borrow_mut().define(variable.clone(), item);
                    let result = self.eval_block(body)?;
                    match result {
                        Value::Return(_) => return Ok(result),
                        Value::Break => break,
                        Value::Continue => continue,
                        _ => {}
                    }
                }
                
                Ok(Value::Null)
            }
            
            Statement::Function { name, params, body, .. } => {
                let func = Value::Function {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    closure: Rc::clone(&self.env),
                };
                self.env.borrow_mut().define(name.clone(), func);
                Ok(Value::Null)
            }
            
            Statement::Break { .. } => Ok(Value::Break),
            Statement::Continue { .. } => Ok(Value::Continue),
            
            Statement::Assign { target, operator, value, span } => {
                let new_val = self.eval_expression(value)?;
                
                // For compound operators, compute the combined value
                let final_val = match operator {
                    AssignOp::Assign => new_val,
                    _ => {
                        let current = self.env.borrow().get(target).ok_or_else(|| ZyntError::Undefined {
                            name: target.clone(),
                            span: Some(*span),
                        })?;
                        
                        match operator {
                            AssignOp::AddAssign => self.eval_binary_op(BinaryOp::Add, current, new_val, *span)?,
                            AssignOp::SubAssign => self.eval_binary_op(BinaryOp::Sub, current, new_val, *span)?,
                            AssignOp::MulAssign => self.eval_binary_op(BinaryOp::Mul, current, new_val, *span)?,
                            AssignOp::DivAssign => self.eval_binary_op(BinaryOp::Div, current, new_val, *span)?,
                            AssignOp::ModAssign => self.eval_binary_op(BinaryOp::Mod, current, new_val, *span)?,
                            AssignOp::Assign => unreachable!(),
                        }
                    }
                };
                
                // Update the variable
                if !self.env.borrow_mut().set(target, final_val.clone()) {
                    // If set fails, define it in current scope
                    self.env.borrow_mut().define(target.clone(), final_val.clone());
                }
                
                Ok(final_val)
            }
        }
    }

    fn eval_block(&mut self, block: &Block) -> Result<Value, ZyntError> {
        // Create new scope
        let parent = Rc::clone(&self.env);
        self.env = Rc::new(RefCell::new(Environment::with_parent(parent.clone())));
        
        let mut result = Value::Null;
        
        for statement in &block.statements {
            result = self.eval_statement(statement)?;
            
            // Propagate control flow
            match &result {
                Value::Return(_) | Value::Break | Value::Continue => {
                    self.env = parent;
                    return Ok(result);
                }
                _ => {}
            }
        }
        
        // Restore parent scope
        self.env = parent;
        
        Ok(result)
    }

    fn eval_expression(&mut self, expr: &Expression) -> Result<Value, ZyntError> {
        match expr {
            Expression::Int(n, _) => Ok(Value::Int(*n)),
            Expression::Float(n, _) => Ok(Value::Float(*n)),
            Expression::String(s, _) => Ok(Value::String(s.clone())),
            Expression::Bool(b, _) => Ok(Value::Bool(*b)),
            Expression::Null(_) => Ok(Value::Null),
            
            Expression::Ident(name, span) => {
                self.env.borrow().get(name).ok_or_else(|| ZyntError::Undefined {
                    name: name.clone(),
                    span: Some(*span),
                })
            }
            
            Expression::Binary { left, operator, right, span } => {
                let lval = self.eval_expression(left)?;
                let rval = self.eval_expression(right)?;
                self.eval_binary_op(*operator, lval, rval, *span)
            }
            
            Expression::Unary { operator, operand, span } => {
                let val = self.eval_expression(operand)?;
                self.eval_unary_op(*operator, val, *span)
            }
            
            Expression::Call { callee, arguments, span } => {
                self.check_recursion_depth(*span)?;
                
                // Evaluate all arguments first
                let mut args = Vec::new();
                for arg in arguments {
                    args.push(self.eval_expression(arg)?);
                }
                
                // Check if callee is an identifier for HOF dispatch
                if let Expression::Ident(name, _) = callee.as_ref() {
                    if let Some(result) = self.try_hof_dispatch(name, args.clone(), *span) {
                        return result;
                    }
                }
                
                // Normal function call
                let func = self.eval_expression(callee)?;
                self.call_function(func, args, *span)
            }
            
            Expression::Pipe { left, right, span } => {
                // Pipe: left |> right  =>  right(left)
                let left_val = self.eval_expression(left)?;
                
                // Get the function from right
                let func = self.eval_expression(right)?;
                
                // Call with left_val as the first argument
                self.call_function(func, vec![left_val], *span)
            }
            
            Expression::Array { elements, .. } => {
                let mut items = Vec::new();
                for elem in elements {
                    items.push(self.eval_expression(elem)?);
                }
                Ok(Value::Array(Rc::new(RefCell::new(items))))
            }
            
            Expression::Object { pairs, .. } => {
                let mut map = HashMap::new();
                for (key, value) in pairs {
                    map.insert(key.clone(), self.eval_expression(value)?);
                }
                Ok(Value::Object(Rc::new(RefCell::new(map))))
            }
            
            Expression::Member { object, field, span } => {
                let obj = self.eval_expression(object)?;
                match obj {
                    Value::Object(map) => {
                        map.borrow().get(field).cloned().ok_or_else(|| ZyntError::Undefined {
                            name: field.clone(),
                            span: Some(*span),
                        })
                    }
                    _ => Err(ZyntError::Type {
                        expected: "object".to_string(),
                        got: obj.type_name().to_string(),
                        span: Some(*span),
                    }),
                }
            }
            
            Expression::Index { object, index, span } => {
                let obj = self.eval_expression(object)?;
                let idx = self.eval_expression(index)?;
                
                match (&obj, &idx) {
                    (Value::Array(arr), Value::Int(i)) => {
                        let idx = if *i < 0 {
                            (arr.borrow().len() as i64 + i) as usize
                        } else {
                            *i as usize
                        };
                        arr.borrow().get(idx).cloned().ok_or_else(|| ZyntError::IndexOutOfBounds {
                            index: *i,
                            length: arr.borrow().len(),
                            span: Some(*span),
                        })
                    }
                    (Value::String(s), Value::Int(i)) => {
                        let chars: Vec<char> = s.chars().collect();
                        let idx = if *i < 0 {
                            (chars.len() as i64 + i) as usize
                        } else {
                            *i as usize
                        };
                        chars.get(idx).map(|c| Value::String(c.to_string())).ok_or_else(|| ZyntError::IndexOutOfBounds {
                            index: *i,
                            length: chars.len(),
                            span: Some(*span),
                        })
                    }
                    (Value::Object(map), Value::String(key)) => {
                        map.borrow().get(key).cloned().ok_or_else(|| ZyntError::Undefined {
                            name: key.clone(),
                            span: Some(*span),
                        })
                    }
                    _ => Err(ZyntError::Type {
                        expected: "array or object".to_string(),
                        got: obj.type_name().to_string(),
                        span: Some(*span),
                    }),
                }
            }
            
            Expression::Lambda { params, body, .. } => {
                Ok(Value::Function {
                    name: "<lambda>".to_string(),
                    params: params.clone(),
                    body: Block::new(
                        vec![Statement::Return {
                            value: Some(*body.clone()),
                            span: body.span(),
                        }],
                        body.span(),
                    ),
                    closure: Rc::clone(&self.env),
                })
            }
            
            Expression::FunctionExpr { params, body, .. } => {
                // Anonymous function with block body - true closure
                Ok(Value::Function {
                    name: "<anonymous>".to_string(),
                    params: params.clone(),
                    body: body.clone(),
                    closure: Rc::clone(&self.env),
                })
            }
            
            Expression::Grouped { expression, .. } => {
                self.eval_expression(expression)
            }
        }
    }

    fn eval_binary_op(
        &self,
        op: BinaryOp,
        left: Value,
        right: Value,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError> {
        match op {
            BinaryOp::Add => match (&left, &right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
                (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + *b as f64)),
                (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
                _ => Err(ZyntError::Type {
                    expected: "matching numeric or string types".to_string(),
                    got: format!("{} and {}", left.type_name(), right.type_name()),
                    span: Some(span),
                }),
            },
            BinaryOp::Sub => self.numeric_op(&left, &right, |a, b| a - b, |a, b| a - b, span),
            BinaryOp::Mul => self.numeric_op(&left, &right, |a, b| a * b, |a, b| a * b, span),
            BinaryOp::Div => {
                // Check for division by zero
                match &right {
                    Value::Int(0) => return Err(ZyntError::DivisionByZero { span: Some(span) }),
                    Value::Float(f) if *f == 0.0 => return Err(ZyntError::DivisionByZero { span: Some(span) }),
                    _ => {}
                }
                self.numeric_op(&left, &right, |a, b| a / b, |a, b| a / b, span)
            }
            BinaryOp::Mod => {
                match &right {
                    Value::Int(0) => return Err(ZyntError::DivisionByZero { span: Some(span) }),
                    _ => {}
                }
                self.numeric_op(&left, &right, |a, b| a % b, |a, b| a % b, span)
            }
            BinaryOp::Eq => Ok(Value::Bool(left == right)),
            BinaryOp::NotEq => Ok(Value::Bool(left != right)),
            BinaryOp::Lt => self.comparison_op(&left, &right, |a, b| a < b, |a, b| a < b, span),
            BinaryOp::Gt => self.comparison_op(&left, &right, |a, b| a > b, |a, b| a > b, span),
            BinaryOp::LtEq => self.comparison_op(&left, &right, |a, b| a <= b, |a, b| a <= b, span),
            BinaryOp::GtEq => self.comparison_op(&left, &right, |a, b| a >= b, |a, b| a >= b, span),
            BinaryOp::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
            BinaryOp::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
        }
    }

    fn numeric_op<FI, FF>(
        &self,
        left: &Value,
        right: &Value,
        int_op: FI,
        float_op: FF,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError>
    where
        FI: Fn(i64, i64) -> i64,
        FF: Fn(f64, f64) -> f64,
    {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(int_op(*a, *b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(float_op(*a, *b))),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(float_op(*a as f64, *b))),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(float_op(*a, *b as f64))),
            _ => Err(ZyntError::Type {
                expected: "numeric types".to_string(),
                got: format!("{} and {}", left.type_name(), right.type_name()),
                span: Some(span),
            }),
        }
    }

    fn comparison_op<FI, FF>(
        &self,
        left: &Value,
        right: &Value,
        int_op: FI,
        float_op: FF,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError>
    where
        FI: Fn(i64, i64) -> bool,
        FF: Fn(f64, f64) -> bool,
    {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(int_op(*a, *b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(float_op(*a, *b))),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Bool(float_op(*a as f64, *b))),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(float_op(*a, *b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(int_op(a.cmp(b) as i64, 0))),
            _ => Err(ZyntError::Type {
                expected: "comparable types".to_string(),
                got: format!("{} and {}", left.type_name(), right.type_name()),
                span: Some(span),
            }),
        }
    }

    fn eval_unary_op(
        &self,
        op: UnaryOp,
        val: Value,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError> {
        match op {
            UnaryOp::Neg => match val {
                Value::Int(n) => Ok(Value::Int(-n)),
                Value::Float(n) => Ok(Value::Float(-n)),
                _ => Err(ZyntError::Type {
                    expected: "numeric".to_string(),
                    got: val.type_name().to_string(),
                    span: Some(span),
                }),
            },
            UnaryOp::Not => Ok(Value::Bool(!val.is_truthy())),
        }
    }

    fn call_function(
        &mut self,
        func: Value,
        args: Vec<Value>,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError> {
        match func {
            Value::Function { params, body, closure, .. } => {
                if args.len() != params.len() {
                    return Err(ZyntError::Runtime {
                        message: format!(
                            "Expected {} arguments, got {}",
                            params.len(),
                            args.len()
                        ),
                        span: Some(span),
                    });
                }

                // Create function scope
                let parent_env = Rc::clone(&self.env);
                self.env = Rc::new(RefCell::new(Environment::with_parent(Rc::clone(&closure))));

                // Bind arguments
                for (param, arg) in params.iter().zip(args) {
                    self.env.borrow_mut().define(param.clone(), arg);
                }

                self.current_depth += 1;
                let result = self.eval_block(&body);
                self.current_depth -= 1;

                // Restore environment
                self.env = parent_env;

                match result? {
                    Value::Return(v) => Ok(*v),
                    v => Ok(v),
                }
            }
            Value::Builtin(_, func) => {
                func(args).map_err(|msg| ZyntError::Runtime {
                    message: msg,
                    span: Some(span),
                })
            }
            _ => Err(ZyntError::Type {
                expected: "function".to_string(),
                got: func.type_name().to_string(),
                span: Some(span),
            }),
        }
    }

    fn check_recursion_depth(&self, span: crate::token::Span) -> Result<(), ZyntError> {
        if self.current_depth >= self.max_depth {
            Err(ZyntError::Runtime {
                message: format!("Maximum recursion depth ({}) exceeded", self.max_depth),
                span: Some(span),
            })
        } else {
            Ok(())
        }
    }
    // ========== Higher-Order Functions ==========

    /// Gets the parameter count of a function value
    fn get_function_arity(&self, func: &Value) -> Option<usize> {
        match func {
            Value::Function { params, .. } => Some(params.len()),
            Value::Builtin(_, _) => None, // Builtins don't have fixed arity
            _ => None,
        }
    }

    /// Calls a callback function, adapting the arguments to match the function's arity.
    /// This allows HOFs to pass (item, index) but callbacks can accept just (item).
    fn call_callback(
        &mut self,
        func: Value,
        item: Value,
        index: usize,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError> {
        let arity = self.get_function_arity(&func);
        
        let args = match arity {
            Some(1) => vec![item],
            Some(2) => vec![item, Value::Int(index as i64)],
            Some(3) => vec![item, Value::Int(index as i64)], // For reduce, extra arg passed separately
            _ => vec![item, Value::Int(index as i64)], // Default to passing both
        };
        
        self.call_function(func, args, span)
    }

    /// Calls a reduce callback with (accumulator, item, index)
    fn call_reduce_callback(
        &mut self,
        func: Value,
        acc: Value,
        item: Value,
        index: usize,
        span: crate::token::Span,
    ) -> Result<Value, ZyntError> {
        let arity = self.get_function_arity(&func);
        
        let args = match arity {
            Some(2) => vec![acc, item],
            Some(3) => vec![acc, item, Value::Int(index as i64)],
            _ => vec![acc, item, Value::Int(index as i64)],
        };
        
        self.call_function(func, args, span)
    }


    /// Implements map(array, callback) -> Array
    fn eval_map(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("map() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();
        let mut result = Vec::new();

        for (idx, item) in arr.into_iter().enumerate() {
            let mapped = self.call_callback(callback.clone(), item, idx, span)?;
            result.push(mapped);
        }

        Ok(Value::Array(Rc::new(RefCell::new(result))))
    }

    /// Implements filter(array, callback) -> Array
    fn eval_filter(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("filter() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();
        let mut result = Vec::new();

        for (idx, item) in arr.into_iter().enumerate() {
            let keep = self.call_callback(callback.clone(), item.clone(), idx, span)?;
            if keep.is_truthy() {
                result.push(item);
            }
        }

        Ok(Value::Array(Rc::new(RefCell::new(result))))
    }

    /// Implements reduce(array, callback, initial) -> Value
    fn eval_reduce(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 3 {
            return Err(ZyntError::Runtime {
                message: format!("reduce() takes 3 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();
        let mut accumulator = args[2].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            accumulator = self.call_reduce_callback(
                callback.clone(),
                accumulator,
                item,
                idx,
                span,
            )?;
        }

        Ok(accumulator)
    }

    /// Implements find(array, callback) -> Value|Null
    fn eval_find(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("find() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            let matches = self.call_callback(callback.clone(), item.clone(), idx, span)?;
            if matches.is_truthy() {
                return Ok(item);
            }
        }

        Ok(Value::Null)
    }

    /// Implements find_index(array, callback) -> Int|-1
    fn eval_find_index(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("find_index() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            let matches = self.call_callback(callback.clone(), item, idx, span)?;
            if matches.is_truthy() {
                return Ok(Value::Int(idx as i64));
            }
        }

        Ok(Value::Int(-1))
    }

    /// Implements some(array, callback) -> Bool (true if any element matches)
    fn eval_some(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("some() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            let result = self.call_callback(callback.clone(), item, idx, span)?;
            if result.is_truthy() {
                return Ok(Value::Bool(true));
            }
        }

        Ok(Value::Bool(false))
    }

    /// Implements every(array, callback) -> Bool (true if all elements match)
    fn eval_every(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("every() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            let result = self.call_callback(callback.clone(), item, idx, span)?;
            if !result.is_truthy() {
                return Ok(Value::Bool(false));
            }
        }

        Ok(Value::Bool(true))
    }

    /// Implements each(array, callback) -> Null (for side effects only)
    fn eval_each(&mut self, args: Vec<Value>, span: crate::token::Span) -> Result<Value, ZyntError> {
        if args.len() != 2 {
            return Err(ZyntError::Runtime {
                message: format!("each() takes 2 arguments, got {}", args.len()),
                span: Some(span),
            });
        }

        let arr = match &args[0] {
            Value::Array(a) => a.borrow().clone(),
            _ => return Err(ZyntError::Type {
                expected: "array".to_string(),
                got: args[0].type_name().to_string(),
                span: Some(span),
            }),
        };

        let callback = args[1].clone();

        for (idx, item) in arr.into_iter().enumerate() {
            self.call_callback(callback.clone(), item, idx, span)?;
        }

        Ok(Value::Null)
    }

    /// Tries to dispatch a HOF call. Returns Some(result) if handled, None otherwise.
    fn try_hof_dispatch(&mut self, name: &str, args: Vec<Value>, span: crate::token::Span) -> Option<Result<Value, ZyntError>> {
        match name {
            "map" => Some(self.eval_map(args, span)),
            "filter" => Some(self.eval_filter(args, span)),
            "reduce" => Some(self.eval_reduce(args, span)),
            "find" => Some(self.eval_find(args, span)),
            "find_index" => Some(self.eval_find_index(args, span)),
            "some" => Some(self.eval_some(args, span)),
            "every" => Some(self.eval_every(args, span)),
            "each" => Some(self.eval_each(args, span)),
            _ => None,
        }
    }
}

impl Default for Evaluator {
    fn default() -> Self {
        Self::new()
    }
}

// Built-in functions

fn builtin_print(args: Vec<Value>) -> Result<Value, String> {
    let output: Vec<String> = args.iter().map(|v| v.to_string()).collect();
    println!("{}", output.join(" "));
    Ok(Value::Null)
}

fn builtin_len(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("len() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::Int(s.len() as i64)),
        Value::Array(a) => Ok(Value::Int(a.borrow().len() as i64)),
        Value::Object(o) => Ok(Value::Int(o.borrow().len() as i64)),
        _ => Err(format!("len() not supported for {}", args[0].type_name())),
    }
}

fn builtin_type(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("type() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::String(args[0].type_name().to_string()))
}

fn builtin_range(args: Vec<Value>) -> Result<Value, String> {
    let (start, end) = match args.len() {
        1 => match &args[0] {
            Value::Int(n) => (0, *n),
            _ => return Err("range() requires integer arguments".to_string()),
        },
        2 => match (&args[0], &args[1]) {
            (Value::Int(a), Value::Int(b)) => (*a, *b),
            _ => return Err("range() requires integer arguments".to_string()),
        },
        _ => return Err(format!("range() takes 1 or 2 arguments, got {}", args.len())),
    };

    let items: Vec<Value> = (start..end).map(Value::Int).collect();
    Ok(Value::Array(Rc::new(RefCell::new(items))))
}

fn builtin_push(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("push() takes 2 arguments, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            arr.borrow_mut().push(args[1].clone());
            Ok(Value::Null)
        }
        _ => Err(format!("push() requires an array, got {}", args[0].type_name())),
    }
}

fn builtin_pop(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("pop() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            arr.borrow_mut().pop().ok_or_else(|| "pop() on empty array".to_string())
        }
        _ => Err(format!("pop() requires an array, got {}", args[0].type_name())),
    }
}

fn builtin_str(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("str() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::String(args[0].to_string()))
}

fn builtin_int(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("int() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Float(n) => Ok(Value::Int(*n as i64)),
        Value::String(s) => s.parse::<i64>()
            .map(Value::Int)
            .map_err(|_| format!("Cannot convert '{}' to int", s)),
        Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
        _ => Err(format!("Cannot convert {} to int", args[0].type_name())),
    }
}

fn builtin_float(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("float() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float(*n as f64)),
        Value::Float(n) => Ok(Value::Float(*n)),
        Value::String(s) => s.parse::<f64>()
            .map(Value::Float)
            .map_err(|_| format!("Cannot convert '{}' to float", s)),
        _ => Err(format!("Cannot convert {} to float", args[0].type_name())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn eval(source: &str) -> Result<Value, ZyntError> {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let program = parser.parse()?;
        let mut evaluator = Evaluator::new();
        evaluator.eval(&program)
    }

    #[test]
    fn test_arithmetic() {
        assert_eq!(eval("1 + 2").unwrap(), Value::Int(3));
        assert_eq!(eval("10 - 4").unwrap(), Value::Int(6));
        assert_eq!(eval("3 * 4").unwrap(), Value::Int(12));
        assert_eq!(eval("10 / 2").unwrap(), Value::Int(5));
        assert_eq!(eval("10 % 3").unwrap(), Value::Int(1));
    }

    #[test]
    fn test_variables() {
        assert_eq!(eval("let x = 5\nx").unwrap(), Value::Int(5));
        assert_eq!(eval("let x = 5\nlet y = 10\nx + y").unwrap(), Value::Int(15));
    }

    #[test]
    fn test_functions() {
        let result = eval("fn add(a, b) { return a + b }\nadd(2, 3)").unwrap();
        assert_eq!(result, Value::Int(5));
    }

    #[test]
    fn test_conditionals() {
        assert_eq!(eval("if true { 1 } else { 2 }").unwrap(), Value::Int(1));
        assert_eq!(eval("if false { 1 } else { 2 }").unwrap(), Value::Int(2));
    }

    #[test]
    fn test_arrays() {
        assert_eq!(eval("[1, 2, 3][1]").unwrap(), Value::Int(2));
        assert_eq!(eval("len([1, 2, 3])").unwrap(), Value::Int(3));
    }

    #[test]
    fn test_pipe_operator() {
        // Test that |> passes left value as first argument to right function
        let result = eval("fn double(x) { return x * 2 }\n5 |> double").unwrap();
        assert_eq!(result, Value::Int(10));
    }
}
