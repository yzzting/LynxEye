use crate::languages::{Language, LanguageConfig};
use crate::parser::CodeParser;

/// Function information structure
#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: Option<String>,
    pub start_line: usize,
    pub end_line: usize,
    pub parameter_count: usize,
    pub nloc: usize,
    pub token_count: usize,
    pub ccn: usize,
    pub complexity_score: f64,
}

impl FunctionInfo {
    pub fn new(node: &tree_sitter::Node, code: &str, config: &dyn LanguageConfig) -> Self {
        let start_pos = node.start_position();
        let end_pos = node.end_position();

        // Calculate metrics at creation time
        let source_lines: Vec<&str> = code.lines().collect();
        let nloc = calculate_nloc(node, &source_lines, config);
        let token_count = calculate_token_count(node);
        let ccn = calculate_ccn(node, config);
        let complexity_score = calculate_complexity_score(nloc, ccn, token_count);

        Self {
            name: config.extract_function_name(node, code),
            start_line: start_pos.row + 1,
            end_line: end_pos.row + 1,
            parameter_count: config.count_parameters(node),
            nloc,
            token_count,
            ccn,
            complexity_score,
        }
    }

    /// Get display name: function name or line range for anonymous functions
    pub fn display_name(&self) -> String {
        if let Some(ref name) = self.name {
            name.clone()
        } else {
            // For anonymous functions, show line range
            format!("anonymous@L{}-L{}", self.start_line, self.end_line)
        }
    }
}

/// Code analyzer
pub struct CodeAnalyzer {
    parser: CodeParser,
}

impl CodeAnalyzer {
    pub fn new() -> Self {
        Self {
            parser: CodeParser::new(),
        }
    }

    /// Analyze code with automatic language detection from filename
    pub fn analyze(&mut self, code: &str, filename: &str) -> Result<Vec<FunctionInfo>, String> {
        let ext = std::path::Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let language = Language::from_extension(ext)
            .ok_or_else(|| format!("Unsupported file extension: {}", ext))?;

        self.analyze_with_language(code, language)
    }

    /// Analyze code with specified language
    pub fn analyze_with_language(
        &mut self,
        code: &str,
        language: Language,
    ) -> Result<Vec<FunctionInfo>, String> {
        let tree = self.parser.parse(code, language)?;
        let config = language.config();
        Ok(self.extract_functions(&tree, code, config))
    }

    /// Analyze JavaScript code (convenience method)
    pub fn analyze_javascript(
        &mut self,
        code: &str,
        _filename: &str,
    ) -> Result<Vec<FunctionInfo>, String> {
        self.analyze_with_language(code, Language::JavaScript)
    }

    /// Analyze TypeScript code (convenience method)
    pub fn analyze_typescript(
        &mut self,
        code: &str,
        _filename: &str,
    ) -> Result<Vec<FunctionInfo>, String> {
        self.analyze_with_language(code, Language::TypeScript)
    }

    /// Analyze Rust code (convenience method)
    pub fn analyze_rust(
        &mut self,
        code: &str,
        _filename: &str,
    ) -> Result<Vec<FunctionInfo>, String> {
        self.analyze_with_language(code, Language::Rust)
    }

    /// Extract all functions from syntax tree
    fn extract_functions(
        &self,
        tree: &tree_sitter::Tree,
        code: &str,
        config: &dyn LanguageConfig,
    ) -> Vec<FunctionInfo> {
        let mut functions = Vec::new();
        let mut cursor = tree.walk();
        self.find_functions(&mut cursor, code, config, &mut functions);
        functions
    }

    /// Recursively find function nodes
    fn find_functions(
        &self,
        cursor: &mut tree_sitter::TreeCursor,
        code: &str,
        config: &dyn LanguageConfig,
        functions: &mut Vec<FunctionInfo>,
    ) {
        let node = cursor.node();

        // Check if this is a function node using language config
        if config.is_function_node(node.kind()) {
            functions.push(FunctionInfo::new(&node, code, config));
        }

        // Recursively traverse child nodes
        if cursor.goto_first_child() {
            self.find_functions(cursor, code, config, functions);
            while cursor.goto_next_sibling() {
                self.find_functions(cursor, code, config, functions);
            }
            cursor.goto_parent();
        }
    }
}

impl Default for CodeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if node is a function node
/// This is a convenience function that checks all supported languages
pub fn is_function_node(kind: &str) -> bool {
    // Default to JavaScript behavior for backward compatibility
    matches!(
        kind,
        "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "method_definition"
            | "generator_function_declaration"
            | "function_item"
            | "closure_expression"
    )
}

/// Check if node is a branch node
/// This is a convenience function that checks all supported languages
pub fn is_branch_node(kind: &str) -> bool {
    matches!(
        kind,
        "if_statement"
            | "for_statement"
            | "for_in_statement"
            | "while_statement"
            | "do_statement"
            | "switch_case"
            | "ternary_expression"
            | "conditional_expression"
            | "catch_clause"
            | "&&"
            | "||"
            // Rust-specific
            | "if_expression"
            | "if_let_expression"
            | "for_expression"
            | "while_expression"
            | "while_let_expression"
            | "loop_expression"
            | "match_arm"
            | "?"
    )
}

/// Calculate NLOC (Non-commenting Lines of Code)
pub fn calculate_nloc(
    node: &tree_sitter::Node,
    source_lines: &[&str],
    config: &dyn LanguageConfig,
) -> usize {
    let start_line = node.start_position().row;
    let end_line = node.end_position().row;

    if start_line > end_line {
        return 0;
    }

    let mut nloc = 0;
    for line in source_lines.iter().take(end_line + 1).skip(start_line) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !config.is_comment_line(trimmed) {
            nloc += 1;
        }
    }
    nloc
}

/// Calculate CCN (Cyclomatic Complexity Number)
pub fn calculate_ccn(node: &tree_sitter::Node, config: &dyn LanguageConfig) -> usize {
    let mut ccn = 1; // Base complexity
    let mut cursor = node.walk();

    count_branch_nodes(&mut cursor, config, &mut ccn);
    ccn
}

/// Recursively count branch nodes
fn count_branch_nodes(
    cursor: &mut tree_sitter::TreeCursor,
    config: &dyn LanguageConfig,
    ccn: &mut usize,
) {
    let node = cursor.node();
    let kind = node.kind();

    // Check if this is a branch node using language config
    if config.is_branch_node(kind) {
        *ccn += 1;
    }

    // Recursively traverse child nodes
    if cursor.goto_first_child() {
        count_branch_nodes(cursor, config, ccn);
        while cursor.goto_next_sibling() {
            count_branch_nodes(cursor, config, ccn);
        }
        cursor.goto_parent();
    }
}

/// Calculate token count
pub fn calculate_token_count(node: &tree_sitter::Node) -> usize {
    let mut count = 0;
    let mut cursor = node.walk();

    count_tokens_recursive(&mut cursor, &mut count);
    count
}

/// Recursively calculate token count
fn count_tokens_recursive(cursor: &mut tree_sitter::TreeCursor, count: &mut usize) {
    if cursor.goto_first_child() {
        count_tokens_recursive(cursor, count);
        while cursor.goto_next_sibling() {
            count_tokens_recursive(cursor, count);
        }
        cursor.goto_parent();
    } else {
        *count += 1;
    }
}

/// Check if a function is empty (no meaningful code in body)
/// Empty functions have NLOC <= 1 and very few tokens (just signature + braces)
pub fn is_empty_function(nloc: usize, ccn: usize, token_count: usize) -> bool {
    // Empty function characteristics:
    // - NLOC <= 1 (only the signature line, or signature + empty body on same line)
    // - CCN == 1 (base complexity, no branches)
    // - Token count <= 10 (just function signature tokens like: constructor ( ) { })
    nloc <= 1 && ccn == 1 && token_count <= 10
}

/// Calculate complexity score based on normalized metrics
///
/// Formula: Score = 0.5·CCN_norm + 0.3·NLOC_norm + 0.2·Density_norm
///
/// Empty functions (no meaningful code) return 0.0 score
pub fn calculate_complexity_score(nloc: usize, ccn: usize, token_count: usize) -> f64 {
    // Empty functions get 0 score - they don't need review
    if nloc == 0 || is_empty_function(nloc, ccn, token_count) {
        return 0.0;
    }

    let ccn_norm = (ccn as f64 / 15.0).min(1.0);
    let nloc_norm = (nloc as f64 / 30.0).min(1.0);
    let density = token_count as f64 / nloc as f64;
    let density_norm = (density / 8.0).min(1.0);

    let score = (0.5 * ccn_norm + 0.3 * nloc_norm + 0.2 * density_norm) * 100.0;

    (score * 10.0).round() / 10.0
}
