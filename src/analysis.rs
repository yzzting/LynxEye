use crate::parser::CodeParser;

/// Function information structure
#[derive(Debug)]
pub struct FunctionInfo {
    pub name: Option<String>,
    pub start_line: usize,
    pub parameter_count: usize,
    pub nloc: usize,
    pub token_count: usize,
    pub ccn: usize,
    pub complexity_score: f64,
}

impl FunctionInfo {
    pub fn new(node: &tree_sitter::Node, code: &str) -> Self {
        let start_pos = node.start_position();
        let _end_pos = node.end_position();

        // Calculate metrics at creation time
        let source_lines: Vec<&str> = code.lines().collect();
        let nloc = calculate_nloc(node, &source_lines);
        let token_count = calculate_token_count(node);
        let ccn = calculate_ccn(node);
        let complexity_score = calculate_complexity_score(nloc, ccn, token_count);

        Self {
            name: extract_function_name(node, code),
            start_line: start_pos.row + 1,
            parameter_count: count_parameters(node),
            nloc,
            token_count,
            ccn,
            complexity_score,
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

    /// Analyze JavaScript code
    pub fn analyze_javascript(
        &mut self,
        code: &str,
        _filename: &str,
    ) -> Result<Vec<FunctionInfo>, String> {
        let tree = self.parser.parse_javascript(code)?;
        Ok(self.extract_functions(&tree, code))
    }

    /// Analyze TypeScript code
    pub fn analyze_typescript(
        &mut self,
        code: &str,
        _filename: &str,
    ) -> Result<Vec<FunctionInfo>, String> {
        let tree = self.parser.parse_typescript(code)?;
        Ok(self.extract_functions(&tree, code))
    }

    /// Extract all functions from syntax tree
    fn extract_functions(&self, tree: &tree_sitter::Tree, code: &str) -> Vec<FunctionInfo> {
        let mut functions = Vec::new();
        let mut cursor = tree.walk();
        self.find_functions(&mut cursor, code, &mut functions);
        functions
    }

    /// Recursively find function nodes
    #[allow(clippy::only_used_in_recursion)]
    fn find_functions(
        &self,
        cursor: &mut tree_sitter::TreeCursor,
        code: &str,
        functions: &mut Vec<FunctionInfo>,
    ) {
        let node = cursor.node();

        // Check if this is a function node
        if is_function_node(node.kind()) {
            functions.push(FunctionInfo::new(&node, code));
        }

        // Recursively traverse child nodes
        if cursor.goto_first_child() {
            self.find_functions(cursor, code, functions);
            while cursor.goto_next_sibling() {
                self.find_functions(cursor, code, functions);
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
pub fn is_function_node(kind: &str) -> bool {
    matches!(
        kind,
        "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "method_definition"
            | "generator_function_declaration"
    )
}

/// Helper function to extract variable name from parent context
fn extract_variable_name_from_parent(node: &tree_sitter::Node, code: &str) -> Option<String> {
    // Go up through the tree to find the variable declaration
    let mut cursor = node.walk();

    // Keep going up until we find a variable_declarator or assignment_expression
    loop {
        if !cursor.goto_parent() {
            break; // No more parent
        }

        let current = cursor.node();
        if matches!(
            current.kind(),
            "variable_declarator" | "assignment_expression"
        ) {
            // Found the parent that contains the variable name
            if cursor.goto_first_child() {
                let child = cursor.node();
                if child.kind() == "identifier" {
                    let var_name = code[child.byte_range()].to_string();
                    // Add type indicator for clarity
                    let type_indicator = if node.kind() == "arrow_function" {
                        " (arrow)"
                    } else if node.kind() == "function_expression" {
                        " (func)"
                    } else {
                        ""
                    };
                    return Some(format!("{}{}", var_name, type_indicator));
                }
            }
        } else if current.kind() == "program" {
            // Reached the top level, stop searching
            break;
        }
    }

    None
}

/// Extract function name
fn extract_function_name(node: &tree_sitter::Node, code: &str) -> Option<String> {
    match node.kind() {
        "function_declaration" => {
            let mut cursor = node.walk();
            if cursor.goto_first_child() {
                // Skip 'function' keyword, go to identifier
                if cursor.goto_next_sibling() {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        let name = code[child.byte_range()].to_string();
                        return Some(name);
                    }
                }
            }
        }
        "function_expression" | "arrow_function" => {
            // Look for variable assignment: const foo = function() {} or const foo = () => {}
            return extract_variable_name_from_parent(node, code);
        }
        "method_definition" => {
            let mut cursor = node.walk();
            if cursor.goto_first_child() {
                // Skip possible decorators, etc.
                let child = cursor.node();
                if child.kind() == "property_identifier" {
                    return Some(code[child.byte_range()].to_string());
                }
            }
        }
        _ => {}
    }
    None
}

/// Calculate function parameter count
fn count_parameters(node: &tree_sitter::Node) -> usize {
    let mut cursor = node.walk();
    let mut param_count = 0;

    if cursor.goto_first_child() {
        // Find parameters node
        loop {
            let child = cursor.node();
            if child.kind() == "formal_parameters" {
                if cursor.goto_first_child() {
                    loop {
                        let param = cursor.node();
                        let param_kind = param.kind();

                        // Count all parameter-like nodes
                        // - identifier: plain JS parameters (e.g., function foo(a, b))
                        // - required_parameter: TypeScript typed parameters (e.g., function foo(a: number))
                        // - optional_parameter: TypeScript optional parameters (e.g., function foo(a?: number))
                        // - rest_pattern: rest parameters (e.g., function foo(...args))
                        // - assignment_pattern: default parameters (e.g., function foo(a = 1))
                        if param_kind == "identifier"
                            || param_kind == "required_parameter"
                            || param_kind == "optional_parameter"
                            || param_kind == "rest_pattern"
                            || param_kind == "assignment_pattern"
                        {
                            param_count += 1;
                        }

                        if !cursor.goto_next_sibling() {
                            break;
                        }
                    }
                }
                break;
            }
            if !cursor.goto_next_sibling() {
                break;
            }
        }
    }

    param_count
}

/// Calculate NLOC (Non-commenting Lines of Code)
pub fn calculate_nloc(node: &tree_sitter::Node, source_lines: &[&str]) -> usize {
    let start_line = node.start_position().row;
    let end_line = node.end_position().row;

    // Only reject genuinely invalid cases where start is after end
    // Single-line functions (start_line == end_line) are valid
    if start_line > end_line {
        return 0;
    }

    let mut nloc = 0;
    for line in source_lines.iter().take(end_line + 1).skip(start_line) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with("/*") {
            nloc += 1;
        }
    }
    nloc
}

/// Calculate CCN (Cyclomatic Complexity Number)
pub fn calculate_ccn(node: &tree_sitter::Node) -> usize {
    let mut ccn = 1; // Base complexity
    let mut cursor = node.walk();

    count_branch_nodes(&mut cursor, &mut ccn);
    ccn
}

/// Recursively count branch nodes
fn count_branch_nodes(cursor: &mut tree_sitter::TreeCursor, ccn: &mut usize) {
    let node = cursor.node();

    // Check if this is a branch node
    if is_branch_node(node.kind()) {
        *ccn += 1;
    }

    // Recursively traverse child nodes
    if cursor.goto_first_child() {
        count_branch_nodes(cursor, ccn);
        while cursor.goto_next_sibling() {
            count_branch_nodes(cursor, ccn);
        }
        cursor.goto_parent();
    }
}

/// Check if node is a branch node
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
    )
}

/// Calculate token count (simplified version)
pub fn calculate_token_count(node: &tree_sitter::Node) -> usize {
    let mut count = 0;
    let mut cursor = node.walk();

    count_tokens_recursive(&mut cursor, &mut count);
    count
}

/// Recursively calculate token count
fn count_tokens_recursive(cursor: &mut tree_sitter::TreeCursor, count: &mut usize) {
    // If it's a leaf node, count as token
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

/// Calculate complexity score based on normalized metrics
///
/// Formula: Score = 0.5·CCN_norm + 0.3·NLOC_norm + 0.2·Density_norm
/// where:
/// - CCN_norm = min(CCN / 15.0, 1.0)
/// - NLOC_norm = min(NLOC / 30.0, 1.0)
/// - Density_norm = min((Token/NLOC) / 8.0, 1.0)
///
/// Score range: 0-100
/// - 0-30: Simple function ✅
/// - 30-60: Moderate complexity ⚠️
/// - 60-100: High complexity ❌
pub fn calculate_complexity_score(nloc: usize, ccn: usize, token_count: usize) -> f64 {
    // Handle edge case where NLOC is 0 (shouldn't happen in practice)
    if nloc == 0 {
        return 0.0;
    }

    // Normalize metrics (clamp between 0 and 1)
    let ccn_norm = (ccn as f64 / 15.0).min(1.0);
    let nloc_norm = (nloc as f64 / 30.0).min(1.0);
    let density = token_count as f64 / nloc as f64;
    let density_norm = (density / 8.0).min(1.0);

    // Calculate weighted score (0-100 scale)
    let score = (0.5 * ccn_norm + 0.3 * nloc_norm + 0.2 * density_norm) * 100.0;

    // Round to 1 decimal place for readability
    (score * 10.0).round() / 10.0
}
