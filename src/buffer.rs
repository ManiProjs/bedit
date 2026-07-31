use std::path::PathBuf;

use crate::editor::Editor;

pub struct Buffer {
    pub path: Option<PathBuf>,
    pub editor: Editor,
}

impl Buffer {
    pub fn new(path: Option<PathBuf>) -> Self {
        let editor = match &path {
            Some(path) => Editor::open(path).unwrap_or_else(|_| Editor::new()),

            None => Editor::new(),
        };

        Self { path, editor }
    }

    pub fn name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or("[No Name]".into())
    }
}
