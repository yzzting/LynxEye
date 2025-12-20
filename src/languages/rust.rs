//! Rust language configuration

use super::LanguageConfig;
use tree_sitter::Node;

/// Rust language configuration
pub struct RustConfig;

impl LanguageConfig for RustConfig {
    fn function_node_kinds(&self) -> &'static [&'static str] {
        &[
            "function_item",      // fn foo() {}
            "closure_expression", // |x| x + 1
        ]
    }

    fn branch_node_kinds(&self) -> &'static [&'static str] {
        &[
            "if_expression",
            "if_let_expression",
            "for_expression",
            "while_expression",
            "while_let_expression",
            "loop_expression",
            "match_arm",         // Each match arm adds complexity
            "binary_expression", // Will check for && and || operators
            "?",                 // Error propagation adds a branch
        ]
    }

    fn is_branch_node(&self, kind: &str) -> bool {
        // For binary_expression, we need to check the operator
        // This is handled in the analysis phase
        self.branch_node_kinds().contains(&kind)
    }

    fn extract_function_name(&self, node: &Node, code: &str) -> Option<String> {
        match node.kind() {
            "function_item" => extract_rust_function_name(node, code),
            "closure_expression" => extract_rust_closure_name(node, code),
            _ => None,
        }
    }

    fn count_parameters(&self, node: &Node) -> usize {
        let mut cursor = node.walk();
        let mut param_count = 0;

        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                // Rust uses "parameters" for function parameters
                if child.kind() == "parameters" {
                    if cursor.goto_first_child() {
                        loop {
                            let param = cursor.node();
                            // Count parameter nodes (excluding self parameter for methods)
                            if param.kind() == "parameter" {
                                param_count += 1;
                            } else if param.kind() == "self_parameter" {
                                // Don't count `self` as a parameter for consistency
                            }
                            if !cursor.goto_next_sibling() {
                                break;
                            }
                        }
                    }
                    break;
                }
                // For closures, parameters are in "closure_parameters"
                if child.kind() == "closure_parameters" {
                    if cursor.goto_first_child() {
                        loop {
                            let param = cursor.node();
                            if param.kind() == "parameter" || param.kind() == "identifier" {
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

/// Extract function name from function_item
fn extract_rust_function_name(node: &Node, code: &str) -> Option<String> {
    let mut cursor = node.walk();
    if cursor.goto_first_child() {
        loop {
            let child = cursor.node();
            if child.kind() == "identifier" {
                return Some(code[child.byte_range()].to_string());
            }
            if !cursor.goto_next_sibling() {
                break;
            }
        }
    }
    None
}

/// Extract closure name from parent context
fn extract_rust_closure_name(node: &Node, code: &str) -> Option<String> {
    let mut cursor = node.walk();

    loop {
        if !cursor.goto_parent() {
            break;
        }

        let current = cursor.node();
        // Look for let binding: let foo = |x| ...
        if current.kind() == "let_declaration" {
            if cursor.goto_first_child() {
                loop {
                    let child = cursor.node();
                    if child.kind() == "identifier" {
                        let name = code[child.byte_range()].to_string();
                        return Some(format!("{} (closure)", name));
                    }
                    if !cursor.goto_next_sibling() {
                        break;
                    }
                }
            }
            break;
        }
        // Stop at function boundaries
        if current.kind() == "function_item" || current.kind() == "source_file" {
            break;
        }
    }

    None
}
