# Zynt Language Guide

Complete syntax reference for the Zynt programming language.

## Table of Contents
1. [Basics](#basics)
2. [Data Types](#data-types)
3. [Operators](#operators)
4. [Variables](#variables)
5. [Control Flow](#control-flow)
6. [Functions](#functions)
7. [Pipe Operator](#pipe-operator)
8. [Higher-Order Functions](#higher-order-functions)

---

## Basics

### Comments
```zynt
// Single line comment
```

### Print Output
```zynt
print("Hello, World!")
print("Multiple", "arguments", 123)
```

---

## Data Types

| Type    | Example         | Description            |
| ------- | --------------- | ---------------------- |
| Integer | `42`, `-17`     | 64-bit signed integers |
| Float   | `3.14`, `-0.5`  | 64-bit floating point  |
| String  | `"hello"`       | UTF-8 text             |
| Boolean | `true`, `false` | Logical values         |
| Null    | `null`          | Absence of value       |
| Array   | `[1, 2, 3]`     | Ordered collection     |
| Object  | `{a: 1, b: 2}`  | Key-value pairs        |

### Strings
```zynt
let s = "Hello, World!"
let len = len(s)           // 13
let upper = upper(s)       // "HELLO, WORLD!"
let sub = slice(s, 0, 5)   // "Hello"
```

### Arrays
```zynt
let arr = [1, 2, 3, 4, 5]
let first = arr[0]         // 1
let length = len(arr)      // 5
push(arr, 6)               // [1, 2, 3, 4, 5, 6]
```

### Objects
```zynt
let obj = {name: "Zynt", version: 1}
let name = obj.name        // "Zynt"
let v = obj["version"]     // 1
```

---

## Operators

### Arithmetic
| Operator | Description    | Example        |
| -------- | -------------- | -------------- |
| `+`      | Addition       | `5 + 3` → `8`  |
| `-`      | Subtraction    | `5 - 3` → `2`  |
| `*`      | Multiplication | `5 * 3` → `15` |
| `/`      | Division       | `6 / 3` → `2`  |
| `%`      | Modulo         | `7 % 3` → `1`  |

### Comparison
| Operator | Description      |
| -------- | ---------------- |
| `==`     | Equal            |
| `!=`     | Not equal        |
| `<`      | Less than        |
| `>`      | Greater than     |
| `<=`     | Less or equal    |
| `>=`     | Greater or equal |

### Logical
| Operator | Description |
| -------- | ----------- |
| `&&`     | Logical AND |
| `\|\|`   | Logical OR  |
| `!`      | Logical NOT |

### Assignment
```zynt
let x = 10
x = 20        // Reassignment
x += 5        // x = x + 5
x -= 3        // x = x - 3
x *= 2        // x = x * 2
x /= 4        // x = x / 4
x %= 3        // x = x % 3
```

---

## Variables

```zynt
let name = "Zynt"          // Declare variable
let count = 0              // Initialize
count = count + 1          // Reassign
count += 1                 // Compound assignment
```

---

## Control Flow

### If/Else
```zynt
if condition {
    // true branch
} else if other_condition {
    // second branch
} else {
    // default branch
}
```

### While Loop
```zynt
let i = 0
while i < 10 {
    print(i)
    i += 1
}
```

### For Loop
```zynt
for item in [1, 2, 3] {
    print(item)
}

for i in range(0, 10) {
    print(i)
}
```

### Break/Continue
```zynt
for i in range(0, 100) {
    if i == 5 {
        continue    // Skip to next iteration
    }
    if i == 10 {
        break       // Exit loop
    }
    print(i)
}
```

---

## Functions

### Definition
```zynt
fn greet(name) {
    return "Hello, " + name + "!"
}

let message = greet("World")
print(message)  // "Hello, World!"
```

### Multiple Parameters
```zynt
fn add(a, b) {
    return a + b
}

fn calculate(x, y, z) {
    return x * y + z
}
```

### Functions as Values
```zynt
fn double(x) { return x * 2 }

let func = double
print(func(5))  // 10
```

---

## Pipe Operator

Chain function calls elegantly:

```zynt
// Without pipes
let result = reduce(map(filter(data, isValid), transform), combine, 0)

// With pipes - much cleaner!
let result = data
    |> filter(isValid)
    |> map(transform)
    |> reduce(combine, 0)
```

---

## Higher-Order Functions

Functions that take other functions as arguments.

### map
Transform each element:
```zynt
fn double(x) { return x * 2 }
let result = map([1, 2, 3], double)  // [2, 4, 6]
```

### filter
Keep matching elements:
```zynt
fn isEven(x) { return x % 2 == 0 }
let evens = filter([1, 2, 3, 4], isEven)  // [2, 4]
```

### reduce
Accumulate to single value:
```zynt
fn add(a, b) { return a + b }
let sum = reduce([1, 2, 3, 4], add, 0)  // 10
```

### find
Get first matching element:
```zynt
fn isThree(x) { return x == 3 }
let found = find([1, 2, 3, 4], isThree)  // 3
```

### find_index
Get index of first match:
```zynt
let idx = find_index([1, 2, 3, 4], isThree)  // 2
```

### some
Check if any element matches:
```zynt
let hasEven = some([1, 3, 4, 5], isEven)  // true
```

### every
Check if all elements match:
```zynt
fn positive(x) { return x > 0 }
let allPos = every([1, 2, 3], positive)  // true
```

### each
Iterate for side effects:
```zynt
fn logger(x, i) { print("Index", i, ":", x) }
each([10, 20, 30], logger)
```

---

## Best Practices

1. **Use pipes for readability** - Chain operations instead of nesting
2. **Name functions clearly** - `isValid`, `calculateTotal`, not `f1`, `x`
3. **Keep functions small** - One responsibility per function
4. **Use HOFs** - `map`/`filter`/`reduce` instead of manual loops
