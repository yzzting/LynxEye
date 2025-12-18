//! # Lynx Eye Library
//!
//! A Rust library for code analysis similar to Lizard, focusing on JavaScript and TypeScript.
//! It analyzes function-level code metrics including NLOC, CCN, token count, and parameter count.
//!
//! ## Quick Start
//!
//! ```rust
//! use lynx_eye::{CodeAnalyzer, FunctionInfo};
//!
//! let mut analyzer = CodeAnalyzer::new();
//! let code = "function test(a, b) { return a + b; }";
//! let functions = analyzer.analyze_javascript(code, "example.js").unwrap();
//!
//! for func in functions {
//!     println!("Function: {:?}, NLOC: {}, CCN: {}",
//!              func.name, func.nloc, func.ccn);
//! }
//! ```
//!
//! ## Features
//!
//! - **Multi-language Support**: JavaScript and TypeScript
//! - **Comprehensive Metrics**: NLOC, CCN, token count, parameter count, line numbers
//! - **Tree-sitter Based**: Robust parsing using concrete syntax trees
//! - **Function Detection**: Supports various function types (declarations, expressions, arrow functions, methods)

pub mod analysis;
pub mod parser;

// Re-export commonly used types and functions for convenience
pub use analysis::{
    CodeAnalyzer, FunctionInfo, calculate_complexity_score, is_branch_node, is_function_node,
};
