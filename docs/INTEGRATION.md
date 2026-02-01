# Zynt Integration Guide

Zynt can be used as a **Rust library** or **CLI** for integration into various systems.

## Use Cases

| Integration              | How to Use                        |
| ------------------------ | --------------------------------- |
| **AI Agent Runtime**     | Embed as sandboxed executor       |
| **REST API**             | Use `run_json()` for JSON I/O     |
| **Discord/Telegram Bot** | Parse & execute user commands     |
| **Web Backend**          | Compile to WASM (future)          |
| **Code Playground**      | Use `validate()` for syntax check |
| **DevTools/CLI**         | Direct binary execution           |

---

## 1. Rust Library Integration

```toml
[dependencies]
zynt = "0.1"
```

### Basic Execution
```rust
use zynt::run;
let result = run("1 + 2 * 3").unwrap();
println!("{}", result);  // 7
```

### With Context Injection
```rust
use zynt::{Runtime, Value};

let mut rt = Runtime::new();
rt.inject("user_id", Value::Int(12345));
rt.inject("balance", Value::Float(100.50));

let result = rt.run("balance * 1.1").unwrap();
// 110.55
```

### JSON API (for IPC/REST)
```rust
use zynt::run_json;
let json = run_json(r#"map([1,2,3], fn(x) { return x * 2 })"#);
// {"status":"ok","value":[2,4,6]}
```

---

## 2. CLI Integration

```bash
# Execute file
zynt script.zy

# REPL mode (interactive)
zynt

# JSON output mode (for piping)
zynt --json script.zy
```

---

## 3. API Reference

| Function                       | Purpose                |
| ------------------------------ | ---------------------- |
| `run(source)`                  | Execute & return Value |
| `run_json(source)`             | Execute & return JSON  |
| `Runtime::inject(name, value)` | Inject variable        |
| `Runtime::inject_json(json)`   | Inject JSON object     |
| `validate(source)`             | Syntax check only      |
| `parse(source)`                | Get AST without exec   |

---

## 4. Security Model

- ✅ No filesystem access
- ✅ No network access
- ✅ Memory bounded (max 1000 recursion depth)
- ✅ Deterministic execution

---

## 5. Example: AI Agent Integration

```rust
use zynt::{Runtime, Value};

fn handle_agent_code(code: &str, context: serde_json::Value) -> String {
    let mut rt = Runtime::new();
    
    // Inject context from AI agent
    if let Some(obj) = context.as_object() {
        for (k, v) in obj {
            rt.inject(&k, json_to_value(v));
        }
    }
    
    rt.run_json(code)
}
```
