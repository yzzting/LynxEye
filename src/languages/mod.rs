//! Language configuration module
//!
//! This module provides a trait-based system for supporting multiple programming languages.
//! Each language implements the `LanguageConfig` trait to define its specific syntax patterns.

pub mod javascript;
pub mod rust;

use tree_sitter::Node;

/// Supported programming languages
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    JavaScript,
    TypeScript,
    Rust,
}

impl Language {
    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "js" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
            "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
            "rs" => Some(Language::Rust),
            _ => None,
        }
    }

    /// Get the language configuration
    pub fn config(&self) -> &'static dyn LanguageConfig {
        match self {
            Language::JavaScript | Language::TypeScript => &javascript::JavaScriptConfig,
            Language::Rust => &rust::RustConfig,
        }
    }

    /// Get the tree-sitter language
    pub fn tree_sitter_language(&self) -> tree_sitter::Language {
        match self {
            Language::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Language::Rust => tree_sitter_rust::LANGUAGE.into(),
        }
    }
}

/// Language configuration trait
///
/// Implement this trait to add support for a new programming language.
pub trait LanguageConfig: Sync {
    /// Returns the list of node kinds that represent function definitions
    fn function_node_kinds(&self) -> &'static [&'static str];

    /// Returns the list of node kinds that represent branch points (for CCN calculation)
    fn branch_node_kinds(&self) -> &'static [&'static str];

    /// Check if a node kind is a function node
    fn is_function_node(&self, kind: &str) -> bool {
        self.function_node_kinds().contains(&kind)
    }

    /// Check if a node kind is a branch node
    fn is_branch_node(&self, kind: &str) -> bool {
        self.branch_node_kinds().contains(&kind)
    }

    /// Extract function name from a function node
    fn extract_function_name(&self, node: &Node, code: &str) -> Option<String>;

    /// Count parameters of a function node
    fn count_parameters(&self, node: &Node) -> usize;

    /// Get comment prefixes for this language (for NLOC calculation)
    fn single_line_comment_prefixes(&self) -> &'static [&'static str];

    /// Get multi-line comment start markers
    fn multi_line_comment_start(&self) -> &'static [&'static str];

    /// Check if a line is a comment line
    fn is_comment_line(&self, trimmed_line: &str) -> bool {
        for prefix in self.single_line_comment_prefixes() {
            if trimmed_line.starts_with(prefix) {
                return true;
            }
        }
        for start in self.multi_line_comment_start() {
            if trimmed_line.starts_with(start) {
                return true;
            }
        }
        false
    }
}
