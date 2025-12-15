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

For each function analyzed, Lynx Eye outputs:

```
NLOC CCN token param function@line@file
80 4 320 3 calculate_total@<15@billing.js>
```

Where:
- `NLOC`: Non-commenting lines of code
- `CCN`: Cyclomatic complexity number
- `token`: Number of tokens
- `param`: Number of parameters
- `function@line@file`: Function name, starting line, and file location

### Example

```bash
$ lynx_eye examples/sample.js
45 7 180 2 process_data@<23@examples/sample.js
12 2 48 1 validate_input@<45@examples/sample.js
```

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