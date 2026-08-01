use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

use super::language::Language;

// #[derive(Debug)]
pub struct SyntaxEngine {
    parser: Parser,

    query: Query,
}

impl SyntaxEngine {
    pub fn new(language: Language) -> Self {
        let mut parser = Parser::new();

        parser
            .set_language(&language.tree_sitter_language())
            .unwrap();

        let query = Query::new(&language.tree_sitter_language(), language.query()).unwrap();

        Self { parser, query }
    }

    pub fn highlights(&mut self, source: &str) -> Vec<(usize, usize, String, String)> {
        let Some(tree) = self.parser.parse(source, None) else {
            return Vec::new();
        };

        let root = tree.root_node();

        let mut cursor = QueryCursor::new();

        let mut result = Vec::new();

        let mut matches = cursor.matches(&self.query, root, source.as_bytes());

        while let Some(query_match) = matches.next() {
            for capture in query_match.captures {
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
