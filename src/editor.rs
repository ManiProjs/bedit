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

    pub language_name: String,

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

            language_name: "Plain Text".into(),

            highlights: Vec::new(),
        }
    }

    pub fn with_path(path: Option<&Path>) -> Self {
        let mut editor = Self::new();

        if let Some(path) = path {
            if let Some(language) = Language::from_path(path) {
                editor.language_name = language.name().into();
                editor.syntax = Some(SyntaxEngine::new(language));
            }
        }

        editor
    }

    pub fn set_language(&mut self, language: &str) {
        self.syntax = match language {
            "rust" => {
                self.language_name = "Rust".into();
                Some(SyntaxEngine::new(Language::Rust))
            }

            "python" => {
                self.language_name = "Python".into();
                Some(SyntaxEngine::new(Language::Python))
            }

            "javascript" | "js" => {
                self.language_name = "JavaScript".into();
                Some(SyntaxEngine::new(Language::JavaScript))
            }

            "typescript" | "ts" => {
                self.language_name = "TypeScript".into();
                Some(SyntaxEngine::new(Language::TypeScript))
            }

            "c" => {
                self.language_name = "C".into();
                Some(SyntaxEngine::new(Language::C))
            }

            "cpp" | "c++" => {
                self.language_name = "C++".into();
                Some(SyntaxEngine::new(Language::Cpp))
            }

            "go" => {
                self.language_name = "Go".into();
                Some(SyntaxEngine::new(Language::Go))
            }

            _ => {
                self.language_name = "Plain Text".into();
                None
            }
        };

        self.update_highlights();
    }

    pub fn insert_pair(&mut self, open: char, close: char) {
        let index = self.cursor_position();

        self.buffer.insert_char(index, open);
        self.buffer.insert_char(index + 1, close);

        self.cursor_x += 1;

        self.modified = true;

        self.update_highlights();
    }

    fn highlight_priority(highlight: &Highlight) -> u8 {
        match highlight {
            Highlight::Keyword => 5,
            Highlight::Function => 5,
            Highlight::Type => 4,
            Highlight::String => 4,
            Highlight::Number => 3,
            Highlight::Variable => 2,
            Highlight::Comment => 1,
        }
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

            // Skip duplicate highlights
            if self.highlights.iter().any(|(line, col, len, _)| {
                *line == start_line && *col == char_column && *len == char_length
            }) {
                continue;
            }

            // Remove lower priority overlapping highlights
            self.highlights.retain(|(line, col, len, old)| {
                if *line != start_line {
                    return true;
                }

                let overlap = char_column < *col + *len && *col < char_column + char_length;

                if !overlap {
                    return true;
                }

                Self::highlight_priority(&highlight) >= Self::highlight_priority(old)
            });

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

    pub fn insert_newline(&mut self) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        self.buffer.insert_char(index, '\n');

        self.cursor_y += 1;

        let previous_line = self.buffer.line(self.cursor_y - 1).to_string();

        let mut indent: String = previous_line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();

        match self.language_name.as_str() {
            "Python" => {
                if previous_line.trim_end().ends_with(':') {
                    indent.push_str("    ");
                }
            }

            _ => {
                if previous_line.trim_end().ends_with('{') {
                    indent.push_str("    ");
                }
            }
        }

        let current_line = self.buffer.line(self.cursor_y).to_string();

        if current_line.trim_start().starts_with('}') && indent.ends_with("    ") {
            indent.truncate(indent.len() - 4);
        }

        if !indent.is_empty() {
            let pos = self.buffer.line_to_char(self.cursor_y);

            self.buffer.insert(pos, &indent);
        }

        self.cursor_x = indent.chars().count();

        self.modified = true;

        self.update_highlights();
    }

    pub fn backspace(&mut self) {
        let old_len = self.buffer.len_chars();

        if self.cursor_x > 0 {
            let line = self.buffer.line(self.cursor_y).to_string();

            let before_cursor: String = line.chars().take(self.cursor_x).collect();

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
        let len = self.buffer.line(self.cursor_y).len_chars();

        if self.cursor_x < len {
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
        let len = self.buffer.line(self.cursor_y).len_chars();

        if self.cursor_x > len {
            self.cursor_x = len;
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

    pub fn open(path: &Path) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;

        let language = Language::from_path(path);

        let mut editor = Self {
            buffer: Rope::from_str(&content),

            cursor_x: 0,
            cursor_y: 0,

            scroll_x: 0,
            scroll_y: 0,

            undo_stack: Vec::new(),
            redo_stack: Vec::new(),

            modified: false,

            syntax: language.clone().map(SyntaxEngine::new),

            language_name: language
                .map(|l| l.name().into())
                .unwrap_or("Plain Text".into()),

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
