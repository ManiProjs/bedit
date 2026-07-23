use std::fmt;

use tree_sitter::{Parser, Query, QueryCursor, StreamingIteratorMut, Tree};

use super::language::Language;

pub struct SyntaxEngine {
    parser: Parser,
    query: Query,
}

impl fmt::Debug for SyntaxEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyntaxEngine").finish()
    }
}

impl SyntaxEngine {
    pub fn new(language: Language) -> Self {
        let mut parser = Parser::new();

        let ts_language = match language {
            Language::Rust => tree_sitter_rust::LANGUAGE.into(),

            Language::Python => tree_sitter_python::LANGUAGE.into(),

            Language::JavaScript => tree_sitter_javascript::LANGUAGE.into(),

            Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),

            Language::C => tree_sitter_c::LANGUAGE.into(),

            Language::Cpp => tree_sitter_cpp::LANGUAGE.into(),

            Language::Go => tree_sitter_go::LANGUAGE.into(),
        };

        parser.set_language(&ts_language).unwrap();

        let query_source = match language {
            Language::Rust => include_str!("queries/rust.scm"),

            // Temporary:
            // add other languages later
            _ => include_str!("queries/rust.scm"),
        };

        let query = Query::new(&ts_language, query_source).unwrap();

        Self { parser, query }
    }

    pub fn parse(&mut self, source: &str) -> Option<Tree> {
        self.parser.parse(source, None)
    }

    pub fn highlights(&mut self, source: &str) -> Vec<(usize, usize, String, String)> {
        let Some(tree) = self.parse(source) else {
            return vec![];
        };

        let mut cursor = QueryCursor::new();

        let mut matches = cursor.matches(&self.query, tree.root_node(), source.as_bytes());

        let mut result = Vec::new();

        while let Some(m) = matches.next_mut() {
            for capture in m.captures {
                let node = capture.node;

                let capture_name = self
                    .query
                    .capture_names()
                    .get(capture.index as usize)
                    .unwrap()
                    .to_string();

                let text = node.utf8_text(source.as_bytes()).unwrap().to_string();

                result.push((node.start_byte(), node.end_byte(), capture_name, text));
            }
        }

        result
    }
}
