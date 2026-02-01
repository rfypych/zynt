# 🚀 Zynt

**The AI-Native Programming Language**

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Zynt is a sandboxed scripting language designed for AI agents. It provides a safe, token-efficient runtime for executing AI-generated code without filesystem or network access.

## ✨ Features

- **🔒 Sandboxed** - No filesystem, network, or system access
- **⚡ Token-Efficient** - Minimal syntax optimized for LLM output
- **🔗 Pipe Operator** - Functional data pipelines with `|>`
- **📦 Rich Stdlib** - 58+ built-in functions
- **🎯 HOFs** - `map`, `filter`, `reduce`, `find`, and more

## 📦 Installation

```bash
# From source
git clone https://github.com/rfypych/zynt
cd zynt
cargo install --path .

# Run a script
zynt script.zy

# Start REPL
zynt
```

## 🚀 Quick Start

```zynt
// Hello World
print("Hello, Zynt!")

// Variables and functions
let numbers = [1, 2, 3, 4, 5]

fn double(x) { return x * 2 }
fn isEven(x) { return x % 2 == 0 }

// Pipe operator for data flow
let result = numbers
    |> filter(isEven)
    |> map(double)

print(result)  // [4, 8]

// JSON handling
let data = json_parse('{"name": "Zynt", "version": 1}')
print(data.name)  // Zynt
```

## 📚 Language Overview

### Data Types
```zynt
let num = 42              // Integer
let pi = 3.14             // Float
let name = "Zynt"         // String
let active = true         // Boolean
let empty = null          // Null
let list = [1, 2, 3]      // Array
let obj = {a: 1, b: 2}    // Object
```

### Control Flow
```zynt
if condition {
    // ...
} else {
    // ...
}

while condition {
    // ...
}

for item in array {
    // ...
}
```

### Functions
```zynt
fn greet(name) {
    return "Hello, " + name + "!"
}

// Higher-order functions
let doubled = map([1,2,3], fn(x) { return x * 2 })
let evens = filter([1,2,3,4], fn(x) { return x % 2 == 0 })
let sum = reduce([1,2,3], fn(a,b) { return a + b }, 0)
```

### Pipe Operator
```zynt
// Chain operations elegantly
let result = data
    |> filter(isValid)
    |> map(transform)
    |> reduce(combine, initial)
```

## 📖 Built-in Functions

### String Operations
`split`, `join`, `trim`, `upper`, `lower`, `contains`, `replace`, `slice`, `starts_with`, `ends_with`, `char_at`

### Array Operations
`map`, `filter`, `reduce`, `find`, `find_index`, `some`, `every`, `each`, `sort`, `reverse`, `concat`, `first`, `last`, `flatten`, `unique`, `len`, `push`

### Math Functions
`abs`, `min`, `max`, `floor`, `ceil`, `round`, `pow`, `sqrt`, `sin`, `cos`, `tan`, `log`, `exp`

### Utility Functions
`print`, `type`, `keys`, `values`, `entries`, `from_entries`, `json_parse`, `json_stringify`, `is_null`, `is_array`, `is_object`, `is_string`, `is_number`, `assert`

## 🔧 CLI Usage

```bash
zynt script.zy          # Run a script
zynt --json script.zy   # Output as JSON (for AI consumption)
zynt                    # Interactive REPL
zynt --help             # Help
zynt --version          # Version
```

## 🤖 For AI Agents

Zynt is designed for AI-generated code execution:

```bash
# AI generates code, execute safely
echo 'print(reduce([1,2,3,4,5], fn(a,b){return a+b}, 0))' | zynt

# JSON output mode for parsing
zynt --json script.zy
# {"success":true,"value":"15"}
```

## 🛡️ Security Model

Zynt enforces strict sandboxing:
- ❌ No file system access
- ❌ No network access  
- ❌ No environment variables
- ❌ No process spawning
- ✅ Pure computation only

## 📄 License

MIT License - See [LICENSE](LICENSE) for details.

---

**Built with ❤️ for the Age of AI Agents**
