use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

use ratatui::DefaultTerminal;

use crate::{
    editor::Editor,
    mode::Mode,
    notification::{Level, Notification},
    ui,
};

pub struct App {
    running: bool,

    pub editor: Editor,

    pub mode: Mode,

    pub command: String,

    pub file_path: Option<PathBuf>,

    pub notification: Option<Notification>,

    pub viewport_height: usize,

    pub viewport_width: usize,

    pub search: String,

    pub search_matches: Vec<(usize, usize)>,

    pub current_match: usize,
}

impl App {
    pub fn new(file_path: Option<PathBuf>) -> Self {
        let editor = match &file_path {
            Some(path) => Editor::open(path).unwrap_or_else(|_| Editor::with_path(Some(path))),

            None => Editor::new(),
        };

        Self {
            running: false,

            editor,

            mode: Mode::Normal,

            command: String::new(),

            file_path,

            notification: None,

            viewport_height: 0,

            viewport_width: 0,

            search: String::new(),

            search_matches: Vec::new(),

            current_match: 0,
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;

        while self.running {
            if let Some(notification) = &self.notification {
                if notification.expired() {
                    self.notification = None;
                }
            }

            terminal.draw(|frame| {
                ui::render(frame, &mut self);
            })?;

            self.handle_events()?;
        }

        Ok(())
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    self.on_key(key);
                }
            }
        }

        Ok(())
    }

    fn on_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => {
                self.normal_mode(key);
            }

            Mode::Insert => {
                self.insert_mode(key);
            }

            Mode::Command => {
                self.command_mode(key);
            }

            Mode::Search => {
                self.search_mode(key);
            }
        }
    }

    fn update_scroll(&mut self) {
        self.editor
            .ensure_cursor_visible(self.viewport_height, self.viewport_width);
    }

    fn search_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.search.clear();
            }

            KeyCode::Char(c) => {
                self.search.push(c);
            }

            KeyCode::Backspace => {
                self.search.pop();
            }

            KeyCode::Enter => {
                self.find_matches();

                if !self.search_matches.is_empty() {
                    self.current_match = 0;
                    self.goto_match();
                }

                self.mode = Mode::Normal;
            }

            _ => {}
        }
    }

    fn find_matches(&mut self) {
        self.search_matches.clear();

        for (line_number, line) in self.editor.buffer.lines().enumerate() {
            let text = line.to_string();

            let mut start = 0;

            while let Some(pos) = text[start..].find(&self.search) {
                self.search_matches.push((line_number, start + pos));

                start += pos + self.search.len();
            }
        }
    }

    fn goto_match(&mut self) {
        if let Some((line, column)) = self.search_matches.get(self.current_match) {
            self.editor.cursor_y = *line;
            self.editor.cursor_x = *column;

            self.update_scroll();
        }
    }

    fn normal_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('i') => {
                self.mode = Mode::Insert;
            }

            KeyCode::Char(':') => {
                self.mode = Mode::Command;
                self.command.clear();
            }

            KeyCode::Char('/') => {
                self.mode = Mode::Search;
                self.search.clear();
            }

            KeyCode::Char('h') | KeyCode::Left => {
                self.editor.move_left();
                self.update_scroll();
            }

            KeyCode::Char('j') | KeyCode::Down => {
                self.editor.move_down();
                self.update_scroll();
            }

            KeyCode::Char('k') | KeyCode::Up => {
                self.editor.move_up();
                self.update_scroll();
            }

            KeyCode::Char('l') | KeyCode::Right => {
                self.editor.move_right();
                self.update_scroll();
            }

            KeyCode::Char('u') => {
                self.editor.undo();
            }

            KeyCode::Char('y') => {
                self.editor.redo();
            }

            KeyCode::Char('n') => {
                if !self.search_matches.is_empty() {
                    self.current_match = (self.current_match + 1) % self.search_matches.len();

                    self.goto_match();
                }
            }

            _ => {}
        }
    }

    fn insert_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
            }

            KeyCode::Char(c) => {
                if matches!(c, ')' | ']' | '}' | '"' | '\'') {
                    let line = self.editor.buffer.line(self.editor.cursor_y);

                    if self.editor.cursor_x < line.len_chars()
                        && line.chars().nth(self.editor.cursor_x) == Some(c)
                    {
                        self.editor.move_right();
                        return;
                    }
                }

                match c {
                    '(' => {
                        self.editor.insert_pair('(', ')');
                    }

                    '[' => {
                        self.editor.insert_pair('[', ']');
                    }

                    '{' => {
                        self.editor.insert_pair('{', '}');
                    }

                    '"' => {
                        self.editor.insert_pair('"', '"');
                    }

                    '\'' => {
                        self.editor.insert_pair('\'', '\'');
                    }

                    _ => {
                        self.editor.insert_char(c);
                    }
                }

                self.update_scroll();
            }

            KeyCode::Enter => {
                self.editor.insert_newline();
                self.update_scroll();
            }

            KeyCode::Backspace => {
                self.editor.backspace();
                self.update_scroll();
            }

            KeyCode::Left => {
                self.editor.move_left();
                self.update_scroll();
            }

            KeyCode::Right => {
                self.editor.move_right();
                self.update_scroll();
            }

            KeyCode::Up => {
                self.editor.move_up();
                self.update_scroll();
            }

            KeyCode::Down => {
                self.editor.move_down();
                self.update_scroll();
            }
            KeyCode::Tab => {
                self.editor.insert_tab();

                self.update_scroll();
            }
            _ => {}
        }
    }

    fn command_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.command.clear();
            }

            KeyCode::Char(c) => {
                self.command.push(c);
            }

            KeyCode::Backspace => {
                self.command.pop();
            }

            KeyCode::Enter => {
                self.execute_command();
            }

            _ => {}
        }
    }

    fn execute_command(&mut self) {
        match self.command.as_str() {
            "w" => {
                if let Some(path) = &self.file_path {
                    match self.editor.save(path) {
                        Ok(_) => {
                            self.notify("Written", Level::Info);
                        }

                        Err(err) => {
                            self.notify(format!("Save failed: {err}"), Level::Error);
                        }
                    }
                }
            }

            "q" => {
                if self.editor.modified {
                    self.notify("No write since last change", Level::Warning);
                } else {
                    self.quit();
                }
            }

            "q!" => {
                self.quit();
            }

            "wq" => {
                if let Some(path) = &self.file_path {
                    let _ = self.editor.save(path);
                }

                self.quit();
            }

            "set syntax=rust" => {
                self.editor.set_language("rust");

                self.notify("Syntax: Rust", Level::Info);
            }

            "set syntax=python" => {
                self.editor.set_language("python");

                self.notify("Syntax: Python", Level::Info);
            }

            "set syntax=js" => {
                self.editor.set_language("js");

                self.notify("Syntax: JavaScript", Level::Info);
            }

            "set syntax=ts" => {
                self.editor.set_language("ts");

                self.notify("Syntax: TypeScript", Level::Info);
            }

            "set syntax=c" => {
                self.editor.set_language("c");

                self.notify("Syntax: C", Level::Info);
            }

            "set syntax=cpp" => {
                self.editor.set_language("cpp");

                self.notify("Syntax: C++", Level::Info);
            }

            "set syntax=go" => {
                self.editor.set_language("go");

                self.notify("Syntax: Go", Level::Info);
            }

            _ => {
                self.notify(format!("Unknown command: {}", self.command), Level::Error);
            }
        }

        self.command.clear();
        self.mode = Mode::Normal;
    }

    pub fn notify(&mut self, message: impl Into<String>, level: Level) {
        self.notification = Some(Notification::new(message, level));
    }

    fn quit(&mut self) {
        self.running = false;
    }
}
