use ropey::Rope;

#[derive(Debug)]
pub struct Editor {
    pub buffer: Rope,
    pub cursor_x: usize,
    pub cursor_y: usize,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: Rope::new(),
            cursor_x: 0,
            cursor_y: 0,
        }
    }

    pub fn insert_char(&mut self, c: char) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        self.buffer.insert_char(index, c);
        self.cursor_x += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor_x > 0 {
            // Remove character before cursor
            let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x - 1;

            self.buffer.remove(index..index + 1);
            self.cursor_x -= 1;
        } else if self.cursor_y > 0 {
            // Join current line with previous line
            let current_line_start = self.buffer.line_to_char(self.cursor_y);

            self.buffer
                .remove(current_line_start - 1..current_line_start);

            self.cursor_y -= 1;

            self.cursor_x = self
                .buffer
                .line(self.cursor_y)
                .len_chars()
                .saturating_sub(1);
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
        let line_len = self
            .buffer
            .line(self.cursor_y)
            .len_chars()
            .saturating_sub(1);

        if self.cursor_x > line_len {
            self.cursor_x = line_len;
        }
    }

    pub fn insert_newline(&mut self) {
        let index = self.buffer.line_to_char(self.cursor_y) + self.cursor_x;

        self.buffer.insert_char(index, '\n');

        self.cursor_y += 1;
        self.cursor_x = 0;
    }
}
