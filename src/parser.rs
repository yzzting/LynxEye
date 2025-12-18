use tree_sitter::Parser;

pub enum SupportedLanguage {
    JavaScript,
    TypeScript,
}

pub struct CodeParser {
    parser: Parser,
}

impl CodeParser {
    pub fn new() -> Self {
        let parser = Parser::new();
        Self { parser }
    }

    pub fn parse_code(
        &mut self,
        code: &str,
        language: SupportedLanguage,
    ) -> Result<tree_sitter::Tree, String> {
        let lang = match language {
            SupportedLanguage::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            SupportedLanguage::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        };

        self.parser
            .set_language(&lang)
            .map_err(|e| format!("Failed to set language: {}", e))?;

        self.parser
            .parse(code, None)
            .ok_or_else(|| "Failed to parse code".to_string())
    }

    pub fn parse_javascript(&mut self, code: &str) -> Result<tree_sitter::Tree, String> {
        self.parse_code(code, SupportedLanguage::JavaScript)
    }

    pub fn parse_typescript(&mut self, code: &str) -> Result<tree_sitter::Tree, String> {
        self.parse_code(code, SupportedLanguage::TypeScript)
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
}
