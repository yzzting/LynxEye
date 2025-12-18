# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2025-12-18

### Added

- Initial release of Lynx Eye code analysis tool
- JavaScript and TypeScript support
- Comprehensive function-level metrics:
  - NLOC (Non-commenting Lines of Code)
  - CCN (Cyclomatic Complexity Number)
  - Token count
  - Parameter count
  - Line number tracking
- Multiple output formats: table, JSON, CSV
- Configurable filtering thresholds
- Recursive directory analysis
- Tree-sitter based parsing
- Comprehensive test suite (33 tests)
- Library support with proper API documentation
- Command-line interface with extensive options

### Features

- **Function Detection**: Supports various function types:
  - Function declarations (`function foo() {}`)
  - Function expressions (`const foo = function() {}`)
  - Arrow functions (`const foo = () => {}`)
  - Class methods (`class { method() {} }`)
  - Generator functions (`function* foo() {}`)
- **Parameter Types**: Handles all JavaScript/TypeScript parameter patterns:
  - Regular parameters
  - Optional parameters (`param?: type`)
  - Rest parameters (`...rest`)
  - Default parameters (`param = value`)
- **Complexity Analysis**: Calculates CCN using standard branch nodes:
  - Control flow statements (if, for, while, do)
  - Ternary expressions
  - Logical operators (&&, ||)
  - Switch cases
  - Catch clauses

### Documentation

- Comprehensive README with usage examples
- Detailed metrics explanations
- Rust API documentation
- Development setup instructions
- Architecture documentation

### Code Quality

- 100% test coverage of core functionality
- Clippy-compliant code
- Proper error handling
- Modular architecture with separated concerns
- Clean separation between library and CLI

### Technical Details

- Built with Rust 2021 edition
- Uses tree-sitter v0.25.10 for parsing
- Supports tree-sitter-javascript v0.25.0
- Supports tree-sitter-typescript v0.23.2
- MIT licensed
- Minimum Supported Rust Version (MSRV): 1.70.0

### Compatibility Notes

- **GitHub Actions Support**: Code is compatible with Rust 1.70.0+ for CI/CD compatibility
- **Method Compatibility**: Uses `map_or()` instead of `is_none_or()`/`is_some_and()` for MSRV compatibility
- **Clippy Compatibility**: Allows `clippy::unnecessary_map_or` warnings to prevent conflicts between new Rust versions and MSRV
