//! JavaScript and TypeScript language configuration

use super::LanguageConfig;
use tree_sitter::Node;

/// JavaScript/TypeScript language configuration
pub struct JavaScriptConfig;

impl LanguageConfig for JavaScriptConfig {
    fn function_node_kinds(&self) -> &'static [&'static str] {
        &[
            "function_declaration",
            "function_expression",
            "arrow_function",
            "method_definition",
            "generator_function_declaration",
        ]
    }

    fn branch_node_kinds(&self) -> &'static [&'static str] {
        &[
            "if_statement",
            "for_statement",
            "for_in_statement",
            "while_statement",
            "do_statement",
            "switch_case",
            "ternary_expression",
            "conditional_expression",
            "catch_clause",
            "&&",
            "||",
        ]
    }

    fn extract_function_name(&self, node: &Node, code: &str) -> Option<String> {
        match node.kind() {
            "function_declaration" | "generator_function_declaration" => {
                extract_declaration_name(node, code)
            }
            "function_expression" | "arrow_function" => {
                extract_variable_name_from_parent(node, code)
            }
            "method_definition" => extract_method_name(node, code),
            _ => None,
        }
    }

    fn count_parameters(&self, node: &Node) -> usize {
        let mut cursor = node.walk();
        let mut param_count = 0;

        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                if child.kind() == "formal_parameters" {
                    if cursor.goto_first_child() {
                        loop {
                            let param = cursor.node();
                            let param_kind = param.kind();

                            // Count all parameter-like nodes
                            if matches!(
                                param_kind,
                                "identifier"
                                    | "required_parameter"
                                    | "optional_parameter"
                                    | "rest_pattern"
                                    | "assignment_pattern"
                            ) {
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

    fn single_line_comment_prefixes(&self) -> &'static [&'static str] {
        &["//"]
    }

    fn multi_line_comment_start(&self) -> &'static [&'static str] {
        &["/*"]
    }
}

/// Extract name from function_declaration or generator_function_declaration
fn extract_declaration_name(node: &Node, code: &str) -> Option<String> {
    let mut cursor = node.walk();
    if cursor.goto_first_child() {
        // Skip 'function' keyword, go to identifier
        if cursor.goto_next_sibling() {
            let child = cursor.node();
            if child.kind() == "identifier" {
                return Some(code[child.byte_range()].to_string());
            }
        }
    }
    None
}

/// Extract variable name from parent context (for function expressions and arrow functions)
fn extract_variable_name_from_parent(node: &Node, code: &str) -> Option<String> {
    let mut cursor = node.walk();

    loop {
        if !cursor.goto_parent() {
            break;
        }

        let current = cursor.node();
        if matches!(
            current.kind(),
            "variable_declarator" | "assignment_expression"
        ) {
            if cursor.goto_first_child() {
                let child = cursor.node();
                if child.kind() == "identifier" {
                    let var_name = code[child.byte_range()].to_string();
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
            break;
        }
    }

    None
}

/// Extract method name from method_definition
fn extract_method_name(node: &Node, code: &str) -> Option<String> {
    // Traverse all children to find property_identifier
    // (first child might be accessibility_modifier like 'public', 'private', 'static')
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i)
            && child.kind() == "property_identifier"
        {
            return Some(code[child.byte_range()].to_string());
        }
    }
    None
}
