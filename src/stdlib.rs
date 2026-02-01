//! Zynt Standard Library
//!
//! Core built-in functions for the Zynt runtime.
//! Organized by category: string, json, array, math, utility.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::value::Value;

/// Registers all stdlib functions into the environment.
pub fn register_stdlib(define: &mut impl FnMut(String, Value)) {
    // String functions
    define("split".to_string(), Value::Builtin("split".to_string(), builtin_split));
    define("join".to_string(), Value::Builtin("join".to_string(), builtin_join));
    define("trim".to_string(), Value::Builtin("trim".to_string(), builtin_trim));
    define("upper".to_string(), Value::Builtin("upper".to_string(), builtin_upper));
    define("lower".to_string(), Value::Builtin("lower".to_string(), builtin_lower));
    define("contains".to_string(), Value::Builtin("contains".to_string(), builtin_contains));
    define("replace".to_string(), Value::Builtin("replace".to_string(), builtin_replace));
    define("slice".to_string(), Value::Builtin("slice".to_string(), builtin_slice));
    define("starts_with".to_string(), Value::Builtin("starts_with".to_string(), builtin_starts_with));
    define("ends_with".to_string(), Value::Builtin("ends_with".to_string(), builtin_ends_with));
    define("char_at".to_string(), Value::Builtin("char_at".to_string(), builtin_char_at));
    
    // JSON functions
    define("json_parse".to_string(), Value::Builtin("json_parse".to_string(), builtin_json_parse));
    define("json_stringify".to_string(), Value::Builtin("json_stringify".to_string(), builtin_json_stringify));
    
    
    // Array functions (Note: map, filter, reduce, find, find_index are handled by evaluator)
    define("sort".to_string(), Value::Builtin("sort".to_string(), builtin_sort));
    define("reverse".to_string(), Value::Builtin("reverse".to_string(), builtin_reverse));
    define("concat".to_string(), Value::Builtin("concat".to_string(), builtin_concat));
    define("first".to_string(), Value::Builtin("first".to_string(), builtin_first));
    define("last".to_string(), Value::Builtin("last".to_string(), builtin_last));
    define("flatten".to_string(), Value::Builtin("flatten".to_string(), builtin_flatten));
    define("unique".to_string(), Value::Builtin("unique".to_string(), builtin_unique));
    
    // Math functions
    define("abs".to_string(), Value::Builtin("abs".to_string(), builtin_abs));
    define("min".to_string(), Value::Builtin("min".to_string(), builtin_min));
    define("max".to_string(), Value::Builtin("max".to_string(), builtin_max));
    define("floor".to_string(), Value::Builtin("floor".to_string(), builtin_floor));
    define("ceil".to_string(), Value::Builtin("ceil".to_string(), builtin_ceil));
    define("round".to_string(), Value::Builtin("round".to_string(), builtin_round));
    define("pow".to_string(), Value::Builtin("pow".to_string(), builtin_pow));
    define("sqrt".to_string(), Value::Builtin("sqrt".to_string(), builtin_sqrt));
    define("sin".to_string(), Value::Builtin("sin".to_string(), builtin_sin));
    define("cos".to_string(), Value::Builtin("cos".to_string(), builtin_cos));
    define("tan".to_string(), Value::Builtin("tan".to_string(), builtin_tan));
    define("log".to_string(), Value::Builtin("log".to_string(), builtin_log));
    define("exp".to_string(), Value::Builtin("exp".to_string(), builtin_exp));
    
    // Utility functions
    define("keys".to_string(), Value::Builtin("keys".to_string(), builtin_keys));
    define("values".to_string(), Value::Builtin("values".to_string(), builtin_values));
    define("entries".to_string(), Value::Builtin("entries".to_string(), builtin_entries));
    define("from_entries".to_string(), Value::Builtin("from_entries".to_string(), builtin_from_entries));
    define("is_null".to_string(), Value::Builtin("is_null".to_string(), builtin_is_null));
    define("is_array".to_string(), Value::Builtin("is_array".to_string(), builtin_is_array));
    define("is_object".to_string(), Value::Builtin("is_object".to_string(), builtin_is_object));
    define("is_string".to_string(), Value::Builtin("is_string".to_string(), builtin_is_string));
    define("is_number".to_string(), Value::Builtin("is_number".to_string(), builtin_is_number));
    define("assert".to_string(), Value::Builtin("assert".to_string(), builtin_assert));
}

// ============================================================================
// STRING FUNCTIONS
// ============================================================================

fn builtin_split(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("split() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::String(s), Value::String(delim)) => {
            let parts: Vec<Value> = s.split(delim.as_str())
                .map(|p| Value::String(p.to_string()))
                .collect();
            Ok(Value::Array(Rc::new(RefCell::new(parts))))
        }
        _ => Err("split() requires (string, string)".to_string()),
    }
}

fn builtin_join(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("join() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::Array(arr), Value::String(delim)) => {
            let parts: Vec<String> = arr.borrow().iter()
                .map(|v| v.to_string())
                .collect();
            Ok(Value::String(parts.join(delim)))
        }
        _ => Err("join() requires (array, string)".to_string()),
    }
}

fn builtin_trim(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("trim() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.trim().to_string())),
        _ => Err("trim() requires a string".to_string()),
    }
}

fn builtin_upper(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("upper() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.to_uppercase())),
        _ => Err("upper() requires a string".to_string()),
    }
}

fn builtin_lower(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("lower() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::String(s) => Ok(Value::String(s.to_lowercase())),
        _ => Err("lower() requires a string".to_string()),
    }
}

fn builtin_contains(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("contains() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::String(s), Value::String(substr)) => {
            Ok(Value::Bool(s.contains(substr.as_str())))
        }
        (Value::Array(arr), val) => {
            Ok(Value::Bool(arr.borrow().contains(val)))
        }
        _ => Err("contains() requires (string, string) or (array, value)".to_string()),
    }
}

fn builtin_replace(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 3 {
        return Err(format!("replace() takes 3 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1], &args[2]) {
        (Value::String(s), Value::String(old), Value::String(new)) => {
            Ok(Value::String(s.replace(old.as_str(), new.as_str())))
        }
        _ => Err("replace() requires (string, string, string)".to_string()),
    }
}

fn builtin_slice(args: Vec<Value>) -> Result<Value, String> {
    if args.len() < 2 || args.len() > 3 {
        return Err(format!("slice() takes 2-3 arguments, got {}", args.len()));
    }
    
    let start = match &args[1] {
        Value::Int(n) => *n as usize,
        _ => return Err("slice() start must be an integer".to_string()),
    };
    
    match &args[0] {
        Value::String(s) => {
            let chars: Vec<char> = s.chars().collect();
            let end = if args.len() == 3 {
                match &args[2] {
                    Value::Int(n) => (*n as usize).min(chars.len()),
                    _ => return Err("slice() end must be an integer".to_string()),
                }
            } else {
                chars.len()
            };
            let sliced: String = chars.get(start..end).unwrap_or(&[]).iter().collect();
            Ok(Value::String(sliced))
        }
        Value::Array(arr) => {
            let borrowed = arr.borrow();
            let end = if args.len() == 3 {
                match &args[2] {
                    Value::Int(n) => (*n as usize).min(borrowed.len()),
                    _ => return Err("slice() end must be an integer".to_string()),
                }
            } else {
                borrowed.len()
            };
            let sliced: Vec<Value> = borrowed.get(start..end).unwrap_or(&[]).to_vec();
            Ok(Value::Array(Rc::new(RefCell::new(sliced))))
        }
        _ => Err("slice() requires a string or array".to_string()),
    }
}

fn builtin_starts_with(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("starts_with() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::String(s), Value::String(prefix)) => {
            Ok(Value::Bool(s.starts_with(prefix.as_str())))
        }
        _ => Err("starts_with() requires (string, string)".to_string()),
    }
}

fn builtin_ends_with(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("ends_with() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::String(s), Value::String(suffix)) => {
            Ok(Value::Bool(s.ends_with(suffix.as_str())))
        }
        _ => Err("ends_with() requires (string, string)".to_string()),
    }
}

fn builtin_char_at(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("char_at() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::String(s), Value::Int(idx)) => {
            let chars: Vec<char> = s.chars().collect();
            let i = if *idx < 0 {
                (chars.len() as i64 + idx) as usize
            } else {
                *idx as usize
            };
            match chars.get(i) {
                Some(c) => Ok(Value::String(c.to_string())),
                None => Ok(Value::Null),
            }
        }
        _ => Err("char_at() requires (string, int)".to_string()),
    }
}

// ============================================================================
// JSON FUNCTIONS
// ============================================================================

fn builtin_json_parse(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("json_parse() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::String(s) => parse_json_value(s),
        _ => Err("json_parse() requires a string".to_string()),
    }
}

fn parse_json_value(s: &str) -> Result<Value, String> {
    let s = s.trim();
    
    // Null
    if s == "null" {
        return Ok(Value::Null);
    }
    
    // Boolean
    if s == "true" {
        return Ok(Value::Bool(true));
    }
    if s == "false" {
        return Ok(Value::Bool(false));
    }
    
    // Number
    if let Ok(n) = s.parse::<i64>() {
        return Ok(Value::Int(n));
    }
    if let Ok(n) = s.parse::<f64>() {
        return Ok(Value::Float(n));
    }
    
    // String
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        let inner = &s[1..s.len()-1];
        let unescaped = inner
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\r", "\r");
        return Ok(Value::String(unescaped));
    }
    
    // Array
    if s.starts_with('[') && s.ends_with(']') {
        let inner = &s[1..s.len()-1].trim();
        if inner.is_empty() {
            return Ok(Value::Array(Rc::new(RefCell::new(vec![]))));
        }
        let elements = split_json_elements(inner)?;
        let mut arr = Vec::new();
        for elem in elements {
            arr.push(parse_json_value(&elem)?);
        }
        return Ok(Value::Array(Rc::new(RefCell::new(arr))));
    }
    
    // Object
    if s.starts_with('{') && s.ends_with('}') {
        let inner = &s[1..s.len()-1].trim();
        if inner.is_empty() {
            return Ok(Value::Object(Rc::new(RefCell::new(HashMap::new()))));
        }
        let pairs = split_json_elements(inner)?;
        let mut map = HashMap::new();
        for pair in pairs {
            let colon_pos = find_colon(&pair)?;
            let key_str = pair[..colon_pos].trim();
            let val_str = pair[colon_pos+1..].trim();
            
            // Key must be a string
            if !key_str.starts_with('"') || !key_str.ends_with('"') {
                return Err(format!("Invalid JSON key: {}", key_str));
            }
            let key = key_str[1..key_str.len()-1].to_string();
            let value = parse_json_value(val_str)?;
            map.insert(key, value);
        }
        return Ok(Value::Object(Rc::new(RefCell::new(map))));
    }
    
    Err(format!("Invalid JSON: {}", s))
}

fn split_json_elements(s: &str) -> Result<Vec<String>, String> {
    let mut elements = Vec::new();
    let mut current = String::new();
    let mut depth = 0;
    let mut in_string = false;
    let mut escape = false;
    
    for c in s.chars() {
        if escape {
            current.push(c);
            escape = false;
            continue;
        }
        
        if c == '\\' && in_string {
            current.push(c);
            escape = true;
            continue;
        }
        
        if c == '"' {
            in_string = !in_string;
            current.push(c);
            continue;
        }
        
        if !in_string {
            match c {
                '[' | '{' => {
                    depth += 1;
                    current.push(c);
                }
                ']' | '}' => {
                    depth -= 1;
                    current.push(c);
                }
                ',' if depth == 0 => {
                    elements.push(current.trim().to_string());
                    current = String::new();
                }
                _ => current.push(c),
            }
        } else {
            current.push(c);
        }
    }
    
    if !current.trim().is_empty() {
        elements.push(current.trim().to_string());
    }
    
    Ok(elements)
}

fn find_colon(s: &str) -> Result<usize, String> {
    let mut in_string = false;
    let mut escape = false;
    
    for (i, c) in s.chars().enumerate() {
        if escape {
            escape = false;
            continue;
        }
        if c == '\\' && in_string {
            escape = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if c == ':' && !in_string {
            return Ok(i);
        }
    }
    
    Err("No colon found in JSON pair".to_string())
}

fn builtin_json_stringify(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("json_stringify() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::String(args[0].to_json()))
}

// ============================================================================
// ARRAY FUNCTIONS
// Note: HOFs (map, filter, reduce, find, find_index, some, every, each)
// are implemented in evaluator.rs via try_hof_dispatch for closure support
// ============================================================================

fn builtin_sort(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("sort() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut sorted = arr.borrow().clone();
            sorted.sort_by(|a, b| {
                match (a, b) {
                    (Value::Int(x), Value::Int(y)) => x.cmp(y),
                    (Value::Float(x), Value::Float(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
                    (Value::String(x), Value::String(y)) => x.cmp(y),
                    _ => std::cmp::Ordering::Equal,
                }
            });
            Ok(Value::Array(Rc::new(RefCell::new(sorted))))
        }
        _ => Err("sort() requires an array".to_string()),
    }
}

fn builtin_reverse(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("reverse() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut reversed = arr.borrow().clone();
            reversed.reverse();
            Ok(Value::Array(Rc::new(RefCell::new(reversed))))
        }
        Value::String(s) => {
            Ok(Value::String(s.chars().rev().collect()))
        }
        _ => Err("reverse() requires an array or string".to_string()),
    }
}

fn builtin_concat(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("concat() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::Array(a), Value::Array(b)) => {
            let mut result = a.borrow().clone();
            result.extend(b.borrow().clone());
            Ok(Value::Array(Rc::new(RefCell::new(result))))
        }
        (Value::String(a), Value::String(b)) => {
            Ok(Value::String(format!("{}{}", a, b)))
        }
        _ => Err("concat() requires two arrays or two strings".to_string()),
    }
}

fn builtin_first(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("first() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            Ok(arr.borrow().first().cloned().unwrap_or(Value::Null))
        }
        _ => Err("first() requires an array".to_string()),
    }
}

fn builtin_last(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("last() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            Ok(arr.borrow().last().cloned().unwrap_or(Value::Null))
        }
        _ => Err("last() requires an array".to_string()),
    }
}

fn builtin_flatten(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("flatten() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut result = Vec::new();
            for item in arr.borrow().iter() {
                match item {
                    Value::Array(inner) => {
                        result.extend(inner.borrow().clone());
                    }
                    other => result.push(other.clone()),
                }
            }
            Ok(Value::Array(Rc::new(RefCell::new(result))))
        }
        _ => Err("flatten() requires an array".to_string()),
    }
}

fn builtin_unique(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("unique() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut result = Vec::new();
            for item in arr.borrow().iter() {
                if !result.contains(item) {
                    result.push(item.clone());
                }
            }
            Ok(Value::Array(Rc::new(RefCell::new(result))))
        }
        _ => Err("unique() requires an array".to_string()),
    }
}

// ============================================================================
// MATH FUNCTIONS
// ============================================================================

fn builtin_abs(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("abs() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Int(n.abs())),
        Value::Float(n) => Ok(Value::Float(n.abs())),
        _ => Err("abs() requires a number".to_string()),
    }
}

fn builtin_min(args: Vec<Value>) -> Result<Value, String> {
    if args.is_empty() {
        return Err("min() requires at least 1 argument".to_string());
    }
    
    // Handle array case
    if args.len() == 1 {
        if let Value::Array(arr) = &args[0] {
            let borrowed = arr.borrow();
            if borrowed.is_empty() {
                return Ok(Value::Null);
            }
            let mut min = borrowed[0].clone();
            for v in borrowed.iter().skip(1) {
                match (&min, v) {
                    (Value::Int(a), Value::Int(b)) if b < a => min = v.clone(),
                    (Value::Float(a), Value::Float(b)) if b < a => min = v.clone(),
                    (Value::Int(a), Value::Float(b)) if *b < (*a as f64) => min = v.clone(),
                    (Value::Float(a), Value::Int(b)) if (*b as f64) < *a => min = v.clone(),
                    _ => {}
                }
            }
            return Ok(min);
        }
    }
    
    // Handle multiple arguments
    let mut min = args[0].clone();
    for v in args.iter().skip(1) {
        match (&min, v) {
            (Value::Int(a), Value::Int(b)) if b < a => min = v.clone(),
            (Value::Float(a), Value::Float(b)) if b < a => min = v.clone(),
            (Value::Int(a), Value::Float(b)) if *b < (*a as f64) => min = v.clone(),
            (Value::Float(a), Value::Int(b)) if (*b as f64) < *a => min = v.clone(),
            _ => {}
        }
    }
    Ok(min)
}

fn builtin_max(args: Vec<Value>) -> Result<Value, String> {
    if args.is_empty() {
        return Err("max() requires at least 1 argument".to_string());
    }
    
    // Handle array case
    if args.len() == 1 {
        if let Value::Array(arr) = &args[0] {
            let borrowed = arr.borrow();
            if borrowed.is_empty() {
                return Ok(Value::Null);
            }
            let mut max = borrowed[0].clone();
            for v in borrowed.iter().skip(1) {
                match (&max, v) {
                    (Value::Int(a), Value::Int(b)) if b > a => max = v.clone(),
                    (Value::Float(a), Value::Float(b)) if b > a => max = v.clone(),
                    (Value::Int(a), Value::Float(b)) if *b > (*a as f64) => max = v.clone(),
                    (Value::Float(a), Value::Int(b)) if (*b as f64) > *a => max = v.clone(),
                    _ => {}
                }
            }
            return Ok(max);
        }
    }
    
    let mut max = args[0].clone();
    for v in args.iter().skip(1) {
        match (&max, v) {
            (Value::Int(a), Value::Int(b)) if b > a => max = v.clone(),
            (Value::Float(a), Value::Float(b)) if b > a => max = v.clone(),
            (Value::Int(a), Value::Float(b)) if *b > (*a as f64) => max = v.clone(),
            (Value::Float(a), Value::Int(b)) if (*b as f64) > *a => max = v.clone(),
            _ => {}
        }
    }
    Ok(max)
}

fn builtin_floor(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("floor() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Float(n) => Ok(Value::Int(n.floor() as i64)),
        _ => Err("floor() requires a number".to_string()),
    }
}

fn builtin_ceil(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("ceil() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Float(n) => Ok(Value::Int(n.ceil() as i64)),
        _ => Err("ceil() requires a number".to_string()),
    }
}

fn builtin_round(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("round() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Float(n) => Ok(Value::Int(n.round() as i64)),
        _ => Err("round() requires a number".to_string()),
    }
}

fn builtin_pow(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("pow() takes 2 arguments, got {}", args.len()));
    }
    match (&args[0], &args[1]) {
        (Value::Int(base), Value::Int(exp)) => {
            if *exp >= 0 {
                Ok(Value::Int(base.pow(*exp as u32)))
            } else {
                Ok(Value::Float((*base as f64).powi(*exp as i32)))
            }
        }
        (Value::Float(base), Value::Int(exp)) => Ok(Value::Float(base.powi(*exp as i32))),
        (Value::Int(base), Value::Float(exp)) => Ok(Value::Float((*base as f64).powf(*exp))),
        (Value::Float(base), Value::Float(exp)) => Ok(Value::Float(base.powf(*exp))),
        _ => Err("pow() requires two numbers".to_string()),
    }
}

fn builtin_sqrt(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("sqrt() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).sqrt())),
        Value::Float(n) => Ok(Value::Float(n.sqrt())),
        _ => Err("sqrt() requires a number".to_string()),
    }
}

fn builtin_sin(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("sin() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).sin())),
        Value::Float(n) => Ok(Value::Float(n.sin())),
        _ => Err("sin() requires a number".to_string()),
    }
}

fn builtin_cos(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("cos() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).cos())),
        Value::Float(n) => Ok(Value::Float(n.cos())),
        _ => Err("cos() requires a number".to_string()),
    }
}

fn builtin_tan(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("tan() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).tan())),
        Value::Float(n) => Ok(Value::Float(n.tan())),
        _ => Err("tan() requires a number".to_string()),
    }
}

fn builtin_log(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("log() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).ln())),
        Value::Float(n) => Ok(Value::Float(n.ln())),
        _ => Err("log() requires a number".to_string()),
    }
}

fn builtin_exp(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("exp() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Int(n) => Ok(Value::Float((*n as f64).exp())),
        Value::Float(n) => Ok(Value::Float(n.exp())),
        _ => Err("exp() requires a number".to_string()),
    }
}

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

fn builtin_keys(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("keys() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Object(obj) => {
            let keys: Vec<Value> = obj.borrow().keys()
                .map(|k| Value::String(k.clone()))
                .collect();
            Ok(Value::Array(Rc::new(RefCell::new(keys))))
        }
        _ => Err("keys() requires an object".to_string()),
    }
}

fn builtin_values(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("values() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Object(obj) => {
            let values: Vec<Value> = obj.borrow().values().cloned().collect();
            Ok(Value::Array(Rc::new(RefCell::new(values))))
        }
        _ => Err("values() requires an object".to_string()),
    }
}

fn builtin_entries(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("entries() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Object(obj) => {
            let entries: Vec<Value> = obj.borrow().iter()
                .map(|(k, v)| {
                    Value::Array(Rc::new(RefCell::new(vec![
                        Value::String(k.clone()),
                        v.clone(),
                    ])))
                })
                .collect();
            Ok(Value::Array(Rc::new(RefCell::new(entries))))
        }
        _ => Err("entries() requires an object".to_string()),
    }
}

fn builtin_from_entries(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("from_entries() takes 1 argument, got {}", args.len()));
    }
    match &args[0] {
        Value::Array(arr) => {
            let mut map = HashMap::new();
            for entry in arr.borrow().iter() {
                match entry {
                    Value::Array(pair) => {
                        let borrowed = pair.borrow();
                        if borrowed.len() != 2 {
                            return Err("from_entries() entries must be [key, value] pairs".to_string());
                        }
                        let key = match &borrowed[0] {
                            Value::String(s) => s.clone(),
                            _ => return Err("from_entries() keys must be strings".to_string()),
                        };
                        map.insert(key, borrowed[1].clone());
                    }
                    _ => return Err("from_entries() requires array of [key, value] pairs".to_string()),
                }
            }
            Ok(Value::Object(Rc::new(RefCell::new(map))))
        }
        _ => Err("from_entries() requires an array".to_string()),
    }
}

fn builtin_is_null(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("is_null() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Null)))
}

fn builtin_is_array(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("is_array() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Array(_))))
}

fn builtin_is_object(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("is_object() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Object(_))))
}

fn builtin_is_string(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("is_string() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::String(_))))
}

fn builtin_is_number(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("is_number() takes 1 argument, got {}", args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Int(_) | Value::Float(_))))
}

fn builtin_assert(args: Vec<Value>) -> Result<Value, String> {
    if args.is_empty() || args.len() > 2 {
        return Err(format!("assert() takes 1-2 arguments, got {}", args.len()));
    }
    
    let condition = args[0].is_truthy();
    let message = if args.len() == 2 {
        match &args[1] {
            Value::String(s) => s.clone(),
            _ => "Assertion failed".to_string(),
        }
    } else {
        "Assertion failed".to_string()
    };
    
    if condition {
        Ok(Value::Null)
    } else {
        Err(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_parse() {
        let result = builtin_json_parse(vec![Value::String(r#"{"a": 1, "b": "hello"}"#.to_string())]).unwrap();
        if let Value::Object(obj) = result {
            assert_eq!(obj.borrow().get("a"), Some(&Value::Int(1)));
            assert_eq!(obj.borrow().get("b"), Some(&Value::String("hello".to_string())));
        } else {
            panic!("Expected object");
        }
    }

    #[test]
    fn test_string_ops() {
        assert_eq!(
            builtin_upper(vec![Value::String("hello".to_string())]).unwrap(),
            Value::String("HELLO".to_string())
        );
        assert_eq!(
            builtin_lower(vec![Value::String("HELLO".to_string())]).unwrap(),
            Value::String("hello".to_string())
        );
    }

    #[test]
    fn test_math_ops() {
        assert_eq!(builtin_abs(vec![Value::Int(-5)]).unwrap(), Value::Int(5));
        assert_eq!(builtin_pow(vec![Value::Int(2), Value::Int(3)]).unwrap(), Value::Int(8));
    }
}
