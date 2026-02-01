# Zynt API Reference

All 58+ built-in functions, organized by category.

---

## String Functions

| Function      | Signature                          | Description                 |
| ------------- | ---------------------------------- | --------------------------- |
| `len`         | `len(string) → int`                | Get string length           |
| `split`       | `split(str, delim) → array`        | Split string by delimiter   |
| `join`        | `join(array, delim) → string`      | Join array into string      |
| `trim`        | `trim(str) → string`               | Remove whitespace           |
| `upper`       | `upper(str) → string`              | Convert to uppercase        |
| `lower`       | `lower(str) → string`              | Convert to lowercase        |
| `contains`    | `contains(str, sub) → bool`        | Check if contains substring |
| `replace`     | `replace(str, old, new) → string`  | Replace all occurrences     |
| `slice`       | `slice(str, start, end?) → string` | Extract substring           |
| `starts_with` | `starts_with(str, prefix) → bool`  | Check prefix                |
| `ends_with`   | `ends_with(str, suffix) → bool`    | Check suffix                |
| `char_at`     | `char_at(str, index) → string`     | Get character at index      |

---

## Array Functions

| Function   | Signature                         | Description             |
| ---------- | --------------------------------- | ----------------------- |
| `len`      | `len(array) → int`                | Get array length        |
| `push`     | `push(array, value)`              | Add element to end      |
| `sort`     | `sort(array) → array`             | Sort elements           |
| `reverse`  | `reverse(array) → array`          | Reverse order           |
| `concat`   | `concat(arr1, arr2) → array`      | Combine arrays          |
| `first`    | `first(array) → value`            | Get first element       |
| `last`     | `last(array) → value`             | Get last element        |
| `flatten`  | `flatten(array) → array`          | Flatten nested arrays   |
| `unique`   | `unique(array) → array`           | Remove duplicates       |
| `slice`    | `slice(arr, start, end?) → array` | Extract subarray        |
| `contains` | `contains(arr, value) → bool`     | Check if contains value |

---

## Higher-Order Functions

| Function     | Signature                       | Description                 |
| ------------ | ------------------------------- | --------------------------- |
| `map`        | `map(arr, fn) → array`          | Transform each element      |
| `filter`     | `filter(arr, fn) → array`       | Keep matching elements      |
| `reduce`     | `reduce(arr, fn, init) → value` | Accumulate to single value  |
| `find`       | `find(arr, fn) → value\|null`   | Find first match            |
| `find_index` | `find_index(arr, fn) → int`     | Index of first match, or -1 |
| `some`       | `some(arr, fn) → bool`          | True if any match           |
| `every`      | `every(arr, fn) → bool`         | True if all match           |
| `each`       | `each(arr, fn) → null`          | Iterate for side effects    |

**Callback signatures:**
- 1 argument: `fn(item)`
- 2 arguments: `fn(item, index)`
- reduce: `fn(accumulator, item)` or `fn(acc, item, index)`

---

## Math Functions

| Function | Signature                 | Description       |
| -------- | ------------------------- | ----------------- |
| `abs`    | `abs(n) → number`         | Absolute value    |
| `min`    | `min(a, b, ...) → number` | Minimum value     |
| `max`    | `max(a, b, ...) → number` | Maximum value     |
| `floor`  | `floor(n) → int`          | Round down        |
| `ceil`   | `ceil(n) → int`           | Round up          |
| `round`  | `round(n) → int`          | Round to nearest  |
| `pow`    | `pow(base, exp) → number` | Exponentiation    |
| `sqrt`   | `sqrt(n) → float`         | Square root       |
| `sin`    | `sin(n) → float`          | Sine (radians)    |
| `cos`    | `cos(n) → float`          | Cosine (radians)  |
| `tan`    | `tan(n) → float`          | Tangent (radians) |
| `log`    | `log(n) → float`          | Natural logarithm |
| `exp`    | `exp(n) → float`          | e^n               |

---

## JSON Functions

| Function         | Signature                      | Description            |
| ---------------- | ------------------------------ | ---------------------- |
| `json_parse`     | `json_parse(str) → value`      | Parse JSON string      |
| `json_stringify` | `json_stringify(val) → string` | Convert to JSON string |

---

## Object Functions

| Function       | Signature                    | Description              |
| -------------- | ---------------------------- | ------------------------ |
| `keys`         | `keys(obj) → array`          | Get all keys             |
| `values`       | `values(obj) → array`        | Get all values           |
| `entries`      | `entries(obj) → array`       | Get [key, value] pairs   |
| `from_entries` | `from_entries(arr) → object` | Create object from pairs |

---

## Type Functions

| Function    | Signature               | Description     |
| ----------- | ----------------------- | --------------- |
| `type`      | `type(val) → string`    | Get type name   |
| `is_null`   | `is_null(val) → bool`   | Check if null   |
| `is_array`  | `is_array(val) → bool`  | Check if array  |
| `is_object` | `is_object(val) → bool` | Check if object |
| `is_string` | `is_string(val) → bool` | Check if string |
| `is_number` | `is_number(val) → bool` | Check if number |

---

## Utility Functions

| Function | Signature                   | Description              |
| -------- | --------------------------- | ------------------------ |
| `print`  | `print(...)`                | Output to stdout         |
| `assert` | `assert(cond, msg?)`        | Assert condition is true |
| `range`  | `range(start, end) → array` | Generate number range    |
