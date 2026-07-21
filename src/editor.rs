use std::{fs, path::Path};

use ropey::Rope;

#[derive(Debug)]
pub struct Editor {
    pub buffer: Rope,

    pub cursor_x: usize,
    pub cursor_y: usize,

    pub scroll_x: usize,
    pub scroll_y: usize,

    pub modified: bool,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: Rope::new(),

            cursor_x: 0,
            cursor_y: 0,

            scroll_x: 0,
            scroll_y: 0,

            modified: false,
        }
    }

    pub fn insert_char(&mut self, c: char) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        self.buffer.insert_char(index, c);

        self.cursor_x += 1;
        self.modified = true;
    }

    pub fn insert_newline(&mut self) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        self.buffer.insert_char(index, '\n');

        self.cursor_y += 1;
        self.cursor_x = 0;
        self.modified = true;
    }

    pub fn backspace(&mut self) {
        let old_len = self.buffer.len_chars();
        if self.cursor_x > 0 {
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

        Ok(Self {
            buffer: Rope::from_str(&content),

            cursor_x: 0,
            cursor_y: 0,

            scroll_x: 0,
            scroll_y: 0,

            modified: false,
        })
    }

    pub fn save(&mut self, path: &Path) -> std::io::Result<()> {
        fs::write(path, self.buffer.to_string())?;

        self.modified = false;

        Ok(())
    }
}
