use crate::parser::CodeParser;

/// Function information structure
#[derive(Debug)]
pub struct FunctionInfo {
    pub name: Option<String>,
    pub node_type: String,
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
    pub parameter_count: usize,
    pub nloc: usize,
    pub token_count: usize,
    pub ccn: usize,
}

impl FunctionInfo {
    pub fn new(node: &tree_sitter::Node, code: &str) -> Self {
        let start_pos = node.start_position();
        let end_pos = node.end_position();

        // Calculate metrics at creation time
        let source_lines: Vec<&str> = code.lines().collect();
        let nloc = calculate_nloc(node, &source_lines);
        let token_count = calculate_token_count(node);
        let ccn = calculate_ccn(node);

        Self {
            name: extract_function_name(node, code),
            node_type: node.kind().to_string(),
            start_line: start_pos.row + 1,
            start_column: start_pos.column + 1,
            end_line: end_pos.row + 1,
            end_column: end_pos.column + 1,
            parameter_count: count_parameters(node),
            nloc,
            token_count,
            ccn,
        }
    }

    /// Output function information in format: NLOC CCN token param function@line@file
    pub fn output(&self, nloc: usize, ccn: usize, tokens: usize, filename: &str) -> String {
        let name = self.name.as_deref().unwrap_or("anonymous");
        format!(
            "{} {} {} {} {}@{}@{}",
            nloc, ccn, tokens, self.parameter_count, name, self.start_line, filename
        )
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
fn is_function_node(kind: &str) -> bool {
    matches!(
        kind,
        "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "method_definition"
            | "generator_function_declaration"
    )
}

/// Extract function name
fn extract_function_name(node: &tree_sitter::Node, code: &str) -> Option<String> {
    match node.kind() {
        "function_declaration" => {
            let mut cursor = node.walk();
            if cursor.goto_first_child() {
                let child = cursor.node();
                if child.kind() == "identifier" {
                    return Some(code[child.byte_range()].to_string());
                }
            }
        }
        "function_expression" => {
            // Look for variable assignment: const foo = function() {}
            let mut cursor = node.walk();
            cursor.goto_parent();
            let parent = cursor.node();

            // Check if parent is a variable declaration or assignment
            if parent.kind() == "variable_declarator" {
                if cursor.goto_first_child() {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        return Some(code[child.byte_range()].to_string());
                    }
                }
            } else if parent.kind() == "assignment_expression" {
                if cursor.goto_first_child() {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        return Some(code[child.byte_range()].to_string());
                    }
                }
            }
        }
        "arrow_function" => {
            // Look for variable assignment: const foo = () => {}
            let mut cursor = node.walk();
            cursor.goto_parent();
            let parent = cursor.node();

            if parent.kind() == "variable_declarator" {
                if cursor.goto_first_child() {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        return Some(code[child.byte_range()].to_string());
                    }
                }
            } else if parent.kind() == "assignment_expression" {
                if cursor.goto_first_child() {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        return Some(code[child.byte_range()].to_string());
                    }
                }
            }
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
fn is_branch_node(kind: &str) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_simple_function() {
        let mut analyzer = CodeAnalyzer::new();
        let code = r#"
function hello(name) {
    console.log("Hello, " + name);
}
"#;

        let result = analyzer.analyze_javascript(code, "test.js");
        assert!(result.is_ok());
        let functions = result.unwrap();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, Some("hello".to_string()));
        assert_eq!(functions[0].parameter_count, 1);
    }

    #[test]
    fn test_analyze_arrow_function() {
        let mut analyzer = CodeAnalyzer::new();
        let code = r#"
const add = (a, b) => a + b;
"#;

        let result = analyzer.analyze_javascript(code, "test.js");
        assert!(result.is_ok());
        let functions = result.unwrap();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].node_type, "arrow_function");
        assert_eq!(functions[0].parameter_count, 2);
    }
}
