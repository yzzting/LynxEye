//! JavaScript/TypeScript Code Instrumenter
//!
//! This module transforms source code by inserting trace calls
//! to track which lines are executed at runtime.
//!
//! Supports both JavaScript and TypeScript. TypeScript type declarations
//! (interface, type alias, etc.) are not instrumented as they have no runtime effect.

use std::collections::HashSet;
use tree_sitter::{Node, Tree};

/// Result of instrumentation
#[derive(Debug)]
pub struct InstrumentResult {
    /// The instrumented source code
    pub code: String,
    /// Lines that were actually instrumented (can be traced)
    pub instrumented_lines: HashSet<usize>,
}

/// Instrumenter for JavaScript/TypeScript code
pub struct JsInstrumenter {
    /// Lines that have been instrumented in the last call
    last_instrumented_lines: HashSet<usize>,
    /// Whether we're instrumenting TypeScript
    is_typescript: bool,
}

impl JsInstrumenter {
    pub fn new() -> Self {
        Self {
            last_instrumented_lines: HashSet::new(),
            is_typescript: false,
        }
    }

    /// Set whether we're instrumenting TypeScript
    pub fn set_typescript(&mut self, is_ts: bool) {
        self.is_typescript = is_ts;
    }

    /// Instrument JavaScript/TypeScript source code
    /// Returns the instrumented code with __lynx.hit() calls inserted
    /// and a set of lines that were instrumented
    pub fn instrument(&mut self, source: &str, tree: &Tree, file_name: &str) -> InstrumentResult {
        self.last_instrumented_lines.clear();

        let lines: Vec<&str> = source.lines().collect();
        let mut result_lines: Vec<String> = Vec::with_capacity(lines.len() + 10);

        // Add runtime import at the beginning (use ./ for relative path)
        // This works for both JS and TS (TS accepts require() calls)
        result_lines.push("const __lynx = require('./__lynx_runtime.js');".to_string());
        result_lines.push(String::new());

        // Collect all lines that need instrumentation
        let mut lines_to_instrument: HashSet<usize> = HashSet::new();
        self.collect_instrumentable_lines(tree.root_node(), &mut lines_to_instrument);

        // Process each line
        for (line_idx, line) in lines.iter().enumerate() {
            let line_num = line_idx + 1; // 1-based line number

            if lines_to_instrument.contains(&line_num) && !self.is_empty_or_comment(line) {
                // Insert trace call before this line
                let indent = self.get_indent(line);
                result_lines.push(format!(
                    "{}__lynx.hit('{}', {});",
                    indent, file_name, line_num
                ));
                // Record that this line was actually instrumented
                self.last_instrumented_lines.insert(line_num);
            }

            result_lines.push(line.to_string());
        }

        InstrumentResult {
            code: result_lines.join("\n"),
            instrumented_lines: self.last_instrumented_lines.clone(),
        }
    }

    /// Collect lines that should be instrumented
    fn collect_instrumentable_lines(&self, node: Node, lines: &mut HashSet<usize>) {
        self.collect_instrumentable_lines_inner(node, lines, None);
    }

    fn collect_instrumentable_lines_inner(
        &self,
        node: Node,
        lines: &mut HashSet<usize>,
        parent_kind: Option<&str>,
    ) {
        let kind = node.kind();

        // Instrument statements and expressions that represent execution points
        if self.should_instrument_node(kind) {
            // Skip instrumenting if_statement that's directly inside an else_clause
            // This handles the "else if" pattern where we don't want to instrument
            // the nested if_statement separately
            let is_else_if = kind == "if_statement" && parent_kind == Some("else_clause");

            if !is_else_if {
                let line = node.start_position().row + 1;
                lines.insert(line);
            }
        }

        // Recurse into children, passing current node's kind as parent
        let mut cursor = node.walk();
        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                self.collect_instrumentable_lines_inner(child, lines, Some(kind));

                if !cursor.goto_next_sibling() {
                    break;
                }
            }
        }
    }

    /// Determine if a node kind should be instrumented
    fn should_instrument_node(&self, kind: &str) -> bool {
        // Skip TypeScript-only declarations (no runtime effect)
        if self.is_typescript_declaration(kind) {
            return false;
        }

        matches!(
            kind,
            // Statements that execute code
            "expression_statement"
            | "return_statement"
            | "throw_statement"
            | "break_statement"
            | "continue_statement"
            | "variable_declaration"
            | "lexical_declaration"
            // Control flow - instrument the entry point
            | "if_statement"
            | "for_statement"
            | "for_in_statement"
            | "for_of_statement" // ES6 for-of loop
            | "while_statement"
            | "do_statement"
            | "switch_statement"
            | "try_statement"
        )
    }

    /// Check if a node is a TypeScript-only declaration (no runtime code)
    fn is_typescript_declaration(&self, kind: &str) -> bool {
        matches!(
            kind,
            // Type declarations - no runtime effect
            "interface_declaration"
            | "type_alias_declaration"
            | "ambient_declaration"  // declare ...
            | "module_declaration"   // declare module / namespace
            // Import/export type-only
            | "import_statement"     // Will be handled specially
            | "export_statement" // Will be handled specially
        )
    }

    /// Check if a line is empty or just a comment
    fn is_empty_or_comment(&self, line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.is_empty()
            || trimmed.starts_with("//")
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*')
            || trimmed == "*/"
    }

    /// Get the indentation of a line
    fn get_indent(&self, line: &str) -> String {
        let indent_len = line.len() - line.trim_start().len();
        line[..indent_len].to_string()
    }
}

impl Default for JsInstrumenter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::Language;
    use crate::parser::CodeParser;

    #[test]
    fn test_basic_instrumentation() {
        let source = r#"function add(a, b) {
  return a + b;
}
"#;

        let mut parser = CodeParser::new();
        let tree = parser.parse(source, Language::JavaScript).unwrap();

        let mut instrumenter = JsInstrumenter::new();
        let result = instrumenter.instrument(source, &tree, "test.js");

        assert!(result.code.contains("const __lynx = require"));
        assert!(result.code.contains("__lynx.hit('test.js'"));
        // Line 2 (return statement) should be instrumented
        assert!(result.instrumented_lines.contains(&2));
    }

    #[test]
    fn test_if_statement_instrumentation() {
        let source = r#"function check(x) {
  if (x > 0) {
    return true;
  }
  return false;
}
"#;

        let mut parser = CodeParser::new();
        let tree = parser.parse(source, Language::JavaScript).unwrap();

        let mut instrumenter = JsInstrumenter::new();
        let result = instrumenter.instrument(source, &tree, "test.js");

        // Should have multiple hit calls
        let hit_count = result.code.matches("__lynx.hit").count();
        assert!(
            hit_count >= 3,
            "Expected at least 3 hit calls, got {}",
            hit_count
        );
        // Should track instrumented lines
        assert!(!result.instrumented_lines.is_empty());
    }

    #[test]
    fn test_typescript_instrumentation() {
        let source = r#"interface User {
  name: string;
  age: number;
}

function greet(user: User): string {
  if (user.age > 18) {
    return `Hello, ${user.name}!`;
  }
  return `Hi, ${user.name}!`;
}
"#;

        let mut parser = CodeParser::new();
        let tree = parser.parse(source, Language::TypeScript).unwrap();

        let mut instrumenter = JsInstrumenter::new();
        instrumenter.set_typescript(true);
        let result = instrumenter.instrument(source, &tree, "test.ts");

        // Should have hit calls for executable lines
        assert!(result.code.contains("__lynx.hit('test.ts'"));

        // Interface should NOT be instrumented (lines 1-4)
        assert!(!result.instrumented_lines.contains(&1));
        assert!(!result.instrumented_lines.contains(&2));
        assert!(!result.instrumented_lines.contains(&3));
        assert!(!result.instrumented_lines.contains(&4));

        // Function body should be instrumented
        assert!(result.instrumented_lines.contains(&7)); // if statement
        assert!(result.instrumented_lines.contains(&8)); // return in if
        assert!(result.instrumented_lines.contains(&10)); // return after if
    }
}
