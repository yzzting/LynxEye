//! # Lynx Eye Library
//!
//! A Rust library for code analysis similar to Lizard.
//! It analyzes function-level code metrics including NLOC, CCN, token count, and parameter count.
//!
//! ## Supported Languages
//!
//! - JavaScript (.js, .jsx, .mjs, .cjs)
//! - TypeScript (.ts, .tsx, .mts, .cts)
//! - Rust (.rs)
//!
//! ## Quick Start
//!
//! ```rust
//! use lynx_eye::{CodeAnalyzer, FunctionInfo};
//!
//! let mut analyzer = CodeAnalyzer::new();
//!
//! // Analyze JavaScript
//! let js_code = "function test(a, b) { return a + b; }";
//! let functions = analyzer.analyze(js_code, "example.js").unwrap();
//!
//! // Analyze Rust
//! let rs_code = "fn add(a: i32, b: i32) -> i32 { a + b }";
//! let functions = analyzer.analyze(rs_code, "example.rs").unwrap();
//!
//! for func in functions {
//!     println!("Function: {:?}, NLOC: {}, CCN: {}",
//!              func.name, func.nloc, func.ccn);
//! }
//! ```
//!
//! ## Features
//!
//! - **Multi-language Support**: JavaScript, TypeScript, and Rust
//! - **Comprehensive Metrics**: NLOC, CCN, token count, parameter count, complexity score
//! - **Tree-sitter Based**: Robust parsing using concrete syntax trees
//! - **Extensible**: Easy to add new language support via the `LanguageConfig` trait

pub mod analysis;
pub mod languages;
pub mod parser;
pub mod trace;

// Re-export commonly used types and functions for convenience
pub use analysis::{
    CodeAnalyzer, FunctionInfo, calculate_complexity_score, is_branch_node, is_empty_function,
    is_function_node,
};
pub use languages::Language;
pub use trace::{TraceData, FunctionTraceInfo};
