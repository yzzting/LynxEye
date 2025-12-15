# Lynx Eye

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-2024-orange.svg)](https://www.rust-lang.org)

Lynx Eye is a code analysis tool similar to Lizard, built with Rust and tree-sitter. It analyzes code metrics for JavaScript and TypeScript, focusing on function-level static analysis to help identify complex or oversized functions that may need refactoring.

## Features

- **Multi-language Support**: Analyzes JavaScript and TypeScript code
- **Function-level Analysis**: Extracts detailed metrics for each function
- **Code Complexity Metrics**:
  - NLOC (Non-commenting Lines of Code)
  - CCN (Cyclomatic Complexity Number)
  - Token count
  - Parameter count
- **Configurable Thresholds**: Set custom limits for complexity warnings
- **Fast Performance**: Built with Rust for efficient processing

## Installation

### Prerequisites

- Rust (edition 2024 or later)
- Cargo

### Build from Source

```bash
git clone https://github.com/yzzting/LynxEye.git
cd LynxEye
cargo build --release
```

The release binary will be available at `target/release/lynx_eye`.

## Usage

### Basic Usage

```bash
# Analyze a single file
lynx_eye path/to/file.js

# Analyze multiple files
lynx_eye path/to/file1.js path/to/file2.ts

# Analyze an entire directory
lynx_eye src/
```

### Output Format

For each function analyzed, Lynx Eye outputs a formatted table:

```bash
+------+-----+-------+-------+-----------+------+---------+
| NLOC | CCN | Token | Param | Function  | Line | File    |
+=========================================================+
| 7    | 2   | 30    | 1     | calculateTotal | 1    | test.js |
|------+-----+-------+-------+-----------+------+---------+
| 3    | 1   | 13    | 2     | add       | 14   | test.js |
| 3    | 1   | 13    | 2     | subtract  | 18   | test.js |
+------+-----+-------+-------+-----------+------+---------+
```

## Metrics Explained

### NLOC (Non-commenting Lines of Code)

**What it measures**: The number of lines containing actual code, excluding empty lines and comments.

**How it's calculated**:

- Counts lines within function boundaries
- Excludes empty lines (`line.trim().is_empty()`)
- Excludes single-line comments starting with `//`
- Excludes multi-line comment blocks starting with `/*`

**Example**:

```javascript
function example(param) {    // NLOC: 0 (comment line)
    let result = param;      // NLOC: 1 ✅
    // This is a comment    // NLOC: 0 (comment line)
    return result;           // NLOC: 1 ✅
}                           // NLOC: 1 ✅
// Total NLOC: 3
```

**Why it matters**: High NLOC indicates large functions that may be harder to understand and maintain. Functions with NLOC > 20 often need refactoring.

### CCN (Cyclomatic Complexity Number)

**What it measures**: The number of independent paths through the code, representing decision complexity.

**How it's calculated**:

- Base complexity: 1
- +1 for each decision point (branch nodes):
  - `if` statements
  - `for`, `while`, `do` loops
  - `switch` cases
  - Ternary expressions (`condition ? a : b`)
  - Logical operators (`&&`, `||`)
  - `catch` clauses

**Example**:

```javascript
function example(value) {        // Base CCN: 1
    if (value > 10) {            // +1 = 2
        return value * 2;
    } else if (value < 5) {      // +1 = 3
        return value / 2;
    }
    return value + 1;           // Total CCN: 3
}
```

**Why it matters**: CCN > 10 indicates complex code that's hard to test and maintain. Each additional branch increases testing requirements exponentially.

### Token Count

**What it measures**: The number of smallest syntactic units in the code.

**How it's calculated**: Counts all leaf nodes in the tree-sitter syntax tree.

**Example breakdown**:

```javascript
function add(a, b) { return a + b; }
// Tokens: function, add, (, a, ,, b, ), {, return, a, +, b, ;, }
// Total: 13 tokens
```

**Why it matters**: High token density (Token/NLOC ratio) can indicate complex expressions and potentially hard-to-read code.

### Parameter Count

**What it measures**: The number of parameters a function accepts.

**How it's calculated**: Counts function parameters, supporting:

- Regular parameters: `function(a, b)`
- Optional parameters: `function(a?: number)`
- Rest parameters: `function(...args)`
- Default parameters: `function(a = 1)`

**Example**:

```javascript
function example(required, optional = 5, ...rest) { }
// Parameter count: 3 (required, optional, rest)
```

**Why it matters**: Functions with many parameters (>3-4) are often doing too much and may benefit from parameter objects or refactoring.

### Line Number

**What it measures**: The starting line number of the function in the source file.

**Why it matters**: Helps locate functions in the codebase for review and debugging.

### Function Name

**What it measures**: The identifier of the function. Shows as "anonymous" for unnamed functions.

**Why it matters**: Identifies specific functions that may need attention or refactoring.

### Example

```bash
$ cargo run demo/test.js
+------+-----+-------+-------+-----------+------+---------+
| NLOC | CCN | Token | Param | Function  | Line | File    |
+=========================================================+
| 7    | 2   | 30    | 1     | anonymous | 1    | test.js |
|------+-----+-------+-------+-----------+------+---------+
| 3    | 1   | 13    | 2     | anonymous | 9    | test.js |
|------+-----+-------+-------+-----------+------+---------+
| 3    | 1   | 13    | 2     | add       | 14   | test.js |
|------+-----+-------+-------+-----------+------+---------+
| 3    | 1   | 13    | 2     | subtract  | 18   | test.js |
+------+-----+-------+-------+-----------+------+---------+
```

This output shows:

- `calculateTotal` (lines 1-7): NLOC=7, CCN=2 (contains a for loop), 30 tokens, 1 parameter
- `calculateTax` (lines 9-11): NLOC=3, CCN=1 (simple function), 13 tokens, 2 parameters
- `add` and `subtract` (lines 14-21): NLOC=3, CCN=1 (simple methods), 13 tokens, 2 parameters each

## Development

### Build and Run

```bash
# Build the project
cargo build

# Run in debug mode
cargo run

# Build optimized release version
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run a specific test
cargo test test_function_name
```

### Development Tools

```bash
# Quick check without building
cargo check

# Run linter
cargo clippy

# Format code
cargo fmt

# Clean build artifacts
cargo clean
```

## Architecture

Lynx Eye uses tree-sitter to parse source code into a Concrete Syntax Tree (CST), then:

1. **Tree Traversal**: Identifies function nodes (function declarations, arrow functions, method definitions, etc.)
2. **Metadata Extraction**: Captures function name, start/end lines, and parameters
3. **NLOC Calculation**: Counts non-empty, non-comment lines within function boundaries
4. **CCN Calculation**: Counts branch nodes (if statements, loops, ternary expressions, etc.)

### Supported Function Types

- `function_declaration` - `function foo() {}`
- `function_expression` - `const foo = function() {}`
- `arrow_function` - `const foo = () => {}`
- `method_definition` - Class methods, getters, setters
- `generator_function_declaration` - `function* foo() {}`

### Complexity Nodes

The tool counts the following branch nodes for CCN calculation:

- `if_statement`, `for_statement`, `for_in_statement`
- `while_statement`, `do_statement`
- `switch_case` (each case)
- `ternary_expression` / `conditional_expression`
- `catch_clause`
- `&&` and `||` binary expressions

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## Acknowledgments

- [tree-sitter](https://tree-sitter.github.io/) - Parser generator tool
- [Lizard](https://github.com/terryyin/lizard) - Inspiration for this project
- The Rust community for excellent tooling and libraries
