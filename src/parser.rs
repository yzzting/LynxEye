use crate::languages::Language;
use tree_sitter::Parser;

pub struct CodeParser {
    parser: Parser,
}

impl CodeParser {
    pub fn new() -> Self {
        let parser = Parser::new();
        Self { parser }
    }

    /// Parse code with the specified la nguage
    pub fn parse(&mut self, code: &str, language: Language) -> Result<tree_sitter::Tree, String> {
        let lang = language.tree_sitter_language();

        self.parser
            .set_language(&lang)
            .map_err(|e| format!("Failed to set language: {}", e))?;

        self.parser
            .parse(code, None)
            .ok_or_else(|| "Failed to parse code".to_string())
    }

    /// Parse JavaScript code (convenience method)
    pub fn parse_javascript(&mut self, code: &str) -> Result<tree_sitter::Tree, String> {
        self.parse(code, Language::JavaScript)
    }

    /// Parse TypeScript code (convenience method)
    pub fn parse_typescript(&mut self, code: &str) -> Result<tree_sitter::Tree, String> {
        self.parse(code, Language::TypeScript)
    }

    /// Parse Rust code (convenience method)
    pub fn parse_rust(&mut self, code: &str) -> Result<tree_sitter::Tree, String> {
        self.parse(code, Language::Rust)
    }
}

impl Default for CodeParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_javascript() {
        let mut parser = CodeParser::new();
        let code = r#"
function hello(name) {
    console.log("Hello, " + name + "!");
}
"#;

        let result = parser.parse_javascript(code);
        assert!(result.is_ok());

        let tree = result.unwrap();
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_parse_typescript() {
        let mut parser = CodeParser::new();
        let code = r#"
function hello(name: string): void {
    console.log("Hello, " + name + "!");
}
"#;

        let result = parser.parse_typescript(code);
        assert!(result.is_ok());

        let tree = result.unwrap();
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_parse_rust() {
        let mut parser = CodeParser::new();
        let code = r#"
fn hello(name: &str) {
    println!("Hello, {}!", name);
}
"#;

        let result = parser.parse_rust(code);
        assert!(result.is_ok());

        let tree = result.unwrap();
        assert!(!tree.root_node().has_error());
    }
}
