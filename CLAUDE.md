# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Lynxeye is a code analysis tool similar to Lizard, built with Rust and tree-sitter. It analyzes code metrics for JavaScript and TypeScript, focusing on function-level static analysis.

## Core Objectives

- Analyze function-level code metrics: NLOC (Non-commenting Lines of Code), CCN (Cyclomatic Complexity Number), token count, parameter count
- Identify complex or oversized functions that may need refactoring
- Output warnings when functions exceed configurable thresholds (e.g., CCN > 15)

## Technical Approach

The tool uses tree-sitter to parse source code into a CST (Concrete Syntax Tree), then:

1. Traverse the tree to find function nodes (function_declaration, arrow_function, method_definition, etc.)
2. Extract function metadata (name, start/end line, parameters)
3. Calculate NLOC by counting non-empty, non-comment lines within function boundaries
4. Calculate CCN by counting branch nodes (if_statement, for_statement, while_statement, ternary_expression, etc.)

## Dependencies

- `tree-sitter` (v0.25.10) - Parser generator tool
- `tree-sitter-javascript` (v0.25.0) - JavaScript grammar for tree-sitter
- `tree-sitter-typescript` (v0.23.2) - TypeScript grammar for tree-sitter

## Common Commands

### Build and Run

- `cargo build` - Build the project
- `cargo run` - Build and run the project
- `cargo build --release` - Build optimized release version

### Testing

- `cargo test` - Run all tests
- `cargo test <test_name>` - Run a specific test

### Development

- `cargo check` - Quick check without building
- `cargo clippy` - Run linter
- `cargo fmt` - Format code
- `cargo clean` - Clean build artifacts

## Project Structure

- `src/main.rs` - Main entry point
- `Cargo.toml` - Project configuration and dependencies
- `target/` - Build output directory (gitignored)

## Output Format

For each function, the tool should output:

NLOC CCN token param function@line@file
80 4 320 3 calculate_total@<15@billing.js>

## JS/TS Function Node Types to Detect

- `function_declaration` - function foo() {}
- `function_expression` - const foo = function() {}
- `arrow_function` - const foo = () => {}
- `method_definition` - class methods, getters, setters
- `generator_function_declaration` - function* foo() {}

## Branch Node Types for CCN Calculation

- `if_statement`
- `for_statement`
- `for_in_statement`
- `while_statement`
- `do_statement`
- `switch_case` (each case)
- `ternary_expression` / `conditional_expression`
- `catch_clause`
- `&&` and `||` binary expressions
