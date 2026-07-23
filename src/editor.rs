use std::{fs, path::Path};

use ropey::Rope;

use crate::history::Edit;
use crate::syntax::highlight::Highlight;
use crate::syntax::{engine::SyntaxEngine, language::Language};

pub struct Editor {
    pub buffer: Rope,

    pub cursor_x: usize,
    pub cursor_y: usize,

    pub scroll_x: usize,
    pub scroll_y: usize,

    pub undo_stack: Vec<Edit>,
    pub redo_stack: Vec<Edit>,

    pub modified: bool,

    pub syntax: Option<SyntaxEngine>,

    pub highlights: Vec<(usize, usize, usize, Highlight)>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: Rope::new(),

            cursor_x: 0,
            cursor_y: 0,

            scroll_x: 0,
            scroll_y: 0,

            undo_stack: Vec::new(),
            redo_stack: Vec::new(),

            modified: false,

            syntax: None,

            highlights: Vec::new(),
        }
    }

    pub fn set_language(&mut self, language: &str) {
        self.syntax = match language {
            "rust" => Some(SyntaxEngine::new(Language::Rust)),

            "python" => Some(SyntaxEngine::new(Language::Python)),

            "javascript" | "js" => Some(SyntaxEngine::new(Language::JavaScript)),

            "typescript" | "ts" => Some(SyntaxEngine::new(Language::TypeScript)),

            "c" => Some(SyntaxEngine::new(Language::C)),

            "cpp" | "c++" => Some(SyntaxEngine::new(Language::Cpp)),

            "go" => Some(SyntaxEngine::new(Language::Go)),

            _ => None,
        };

        self.update_highlights();
    }

    pub fn with_path(path: Option<&Path>) -> Self {
        Self {
            syntax: Self::syntax_from_path(path),
            ..Self::new()
        }
    }

    fn syntax_from_path(path: Option<&Path>) -> Option<SyntaxEngine> {
        path.and_then(Language::from_path).map(SyntaxEngine::new)
    }

    pub fn update_highlights(&mut self) {
        let Some(engine) = &mut self.syntax else {
            self.highlights.clear();
            return;
        };

        let source = self.buffer.to_string();

        let raw = engine.highlights(&source);

        self.highlights.clear();

        for (start_byte, end_byte, capture, _) in raw {
            let start_line = self.buffer.byte_to_line(start_byte);

            let start_line_byte = self.buffer.line_to_byte(start_line);

            let char_column =
                self.buffer.byte_to_char(start_byte) - self.buffer.byte_to_char(start_line_byte);

            let char_length =
                self.buffer.byte_to_char(end_byte) - self.buffer.byte_to_char(start_byte);

            let highlight = Highlight::from_capture(&capture);

            self.highlights
                .push((start_line, char_column, char_length, highlight));
        }
    }

    pub fn insert_tab(&mut self) {
        for _ in 0..4 {
            self.insert_char(' ');
        }
    }

    pub fn insert_char(&mut self, c: char) {
        self.buffer.insert_char(self.cursor_position(), c);

        self.undo_stack.push(Edit::Insert {
            x: self.cursor_x,
            y: self.cursor_y,
            text: c.to_string(),
        });

        self.redo_stack.clear();

        self.cursor_x += 1;

        self.modified = true;

        self.update_highlights();
    }

    fn cursor_position(&self) -> usize {
        let mut index = 0;

        for line in 0..self.cursor_y {
            index += self.buffer.line(line).len_chars();
        }

        index + self.cursor_x
    }

    pub fn undo(&mut self) {
        let Some(edit) = self.undo_stack.pop() else {
            return;
        };

        match &edit {
            Edit::Insert { x, y, text } => {
                let index = self.position_to_char_index(*x, *y);

                self.buffer.remove(index..index + text.chars().count());

                self.cursor_x = *x;
                self.cursor_y = *y;
            }

            Edit::Delete { x, y, text } => {
                let index = self.position_to_char_index(*x, *y);

                self.buffer.insert(index, text);

                self.cursor_x = *x;
                self.cursor_y = *y;
            }
        }

        self.redo_stack.push(edit);

        self.modified = true;

        self.update_highlights();
    }

    pub fn redo(&mut self) {
        let Some(edit) = self.redo_stack.pop() else {
            return;
        };

        match &edit {
            Edit::Insert { x, y, text } => {
                let index = self.position_to_char_index(*x, *y);

                self.buffer.insert(index, text);

                self.cursor_x = *x + text.chars().count();

                self.cursor_y = *y;
            }

            Edit::Delete { x, y, text } => {
                let index = self.position_to_char_index(*x, *y);

                self.buffer.remove(index..index + text.chars().count());

                self.cursor_x = *x;
                self.cursor_y = *y;
            }
        }

        self.undo_stack.push(edit);

        self.modified = true;

        self.update_highlights();
    }

    fn position_to_char_index(&self, x: usize, y: usize) -> usize {
        let mut index = 0;

        for line in 0..y {
            index += self.buffer.line(line).len_chars();
        }

        index + x
    }

    pub fn insert_newline(&mut self) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        // Insert newline
        self.buffer.insert_char(index, '\n');

        self.cursor_y += 1;

        // Get previous line indentation
        let previous_line = self.buffer.line(self.cursor_y - 1).to_string();

        let indent: String = previous_line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();

        let mut new_indent = indent;

        let current_line = self.buffer.line(self.cursor_y).to_string();

        if current_line.trim_start().starts_with('}') && new_indent.ends_with("    ") {
            new_indent.truncate(new_indent.len() - 4);
        }

        // Insert indentation
        if !new_indent.is_empty() {
            let pos = self.buffer.line_to_char(self.cursor_y);

            self.buffer.insert(pos, &new_indent);
        }

        self.cursor_x = new_indent.chars().count();

        self.modified = true;

        self.update_highlights();
    }

    pub fn backspace(&mut self) {
        let old_len = self.buffer.len_chars();

        if self.cursor_x > 0 {
            let line = self.buffer.line(self.cursor_y).to_string();

            let before_cursor = &line[..self.cursor_x];

            if before_cursor.ends_with("    ") {
                let start = self.buffer.line_to_char(self.cursor_y) + self.cursor_x - 4;

                self.buffer.remove(start..start + 4);

                self.cursor_x -= 4;

                self.modified = true;

                self.update_highlights();

                return;
            }

            let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x - 1;

            self.buffer.remove(index..index + 1);

            self.cursor_x -= 1;
        } else if self.cursor_y > 0 {
            let line_start = self.buffer.line_to_char(self.cursor_y);

            self.buffer.remove(line_start - 1..line_start);

            self.cursor_y -= 1;

            self.cursor_x = self.buffer.line(self.cursor_y).len_chars();
        }

        if self.buffer.len_chars() != old_len {
            self.modified = true;

            self.update_highlights();
        }
    }

    pub fn move_left(&mut self) {
        self.cursor_x = self.cursor_x.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        let line_len = self.buffer.line(self.cursor_y).len_chars();

        if self.cursor_x < line_len {
            self.cursor_x += 1;
        }
    }

    pub fn move_up(&mut self) {
        self.cursor_y = self.cursor_y.saturating_sub(1);

        self.fix_cursor_x();
    }

    pub fn move_down(&mut self) {
        if self.cursor_y + 1 < self.buffer.len_lines() {
            self.cursor_y += 1;
        }

        self.fix_cursor_x();
    }

    fn fix_cursor_x(&mut self) {
        let line_len = self.buffer.line(self.cursor_y).len_chars();

        if self.cursor_x > line_len {
            self.cursor_x = line_len;
        }
    }

    pub fn ensure_cursor_visible(&mut self, height: usize, width: usize) {
        if self.cursor_y < self.scroll_y {
            self.scroll_y = self.cursor_y;
        }

        if self.cursor_y >= self.scroll_y + height {
            self.scroll_y = self.cursor_y - height + 1;
        }

        if self.cursor_x < self.scroll_x {
            self.scroll_x = self.cursor_x;
        }

        if self.cursor_x >= self.scroll_x + width {
            self.scroll_x = self.cursor_x - width + 1;
        }
    }

    pub fn open(path: &Path) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;

        let syntax = path
            .extension()
            .and_then(|_| Language::from_path(path))
            .map(SyntaxEngine::new);

        let mut editor = Self {
            buffer: Rope::from_str(&content),

            cursor_x: 0,
            cursor_y: 0,

            scroll_x: 0,
            scroll_y: 0,

            undo_stack: Vec::new(),
            redo_stack: Vec::new(),

            modified: false,

            syntax,
            highlights: Vec::new(),
        };

        editor.update_highlights();

        Ok(editor)
    }

    pub fn save(&mut self, path: &Path) -> std::io::Result<()> {
        fs::write(path, self.buffer.to_string())?;

        self.modified = false;

        Ok(())
    }
}
