use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

use ratatui::DefaultTerminal;

use crate::{
    buffer::Buffer,
    mode::Mode,
    notification::{Level, Notification},
    ui,
};

pub struct App {
    running: bool,

    pub buffers: Vec<Buffer>,

    pub current_buffer: usize,

    pub mode: Mode,

    pub command: String,

    pub notification: Option<Notification>,

    pub viewport_height: usize,

    pub viewport_width: usize,

    pub search: String,

    pub search_matches: Vec<(usize, usize)>,

    pub current_match: usize,
}

impl App {
    pub fn new(file_path: Option<PathBuf>) -> Self {
        Self {
            running: false,

            buffers: vec![Buffer::new(file_path)],

            current_buffer: 0,

            mode: Mode::Normal,

            command: String::new(),

            notification: None,

            viewport_height: 0,

            viewport_width: 0,

            search: String::new(),

            search_matches: Vec::new(),

            current_match: 0,
        }
    }

    pub fn editor(&self) -> &crate::editor::Editor {
        &self.buffers[self.current_buffer].editor
    }

    pub fn editor_mut(&mut self) -> &mut crate::editor::Editor {
        &mut self.buffers[self.current_buffer].editor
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
            Mode::Normal => self.normal_mode(key),

            Mode::Insert => self.insert_mode(key),

            Mode::Command => self.command_mode(key),

            Mode::Search => self.search_mode(key),
        }
    }

    fn update_scroll(&mut self) {
        let height = self.viewport_height;
        let width = self.viewport_width;

        self.editor_mut().ensure_cursor_visible(height, width);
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

        let content = self.editor().buffer.to_string();

        for (line_number, line) in content.lines().enumerate() {
            let mut start = 0;

            while let Some(pos) = line[start..].find(&self.search) {
                self.search_matches.push((line_number, start + pos));

                start += pos + self.search.len();
            }
        }
    }

    fn goto_match(&mut self) {
        let Some(&(line, column)) = self.search_matches.get(self.current_match) else {
            return;
        };

        let editor = self.editor_mut();

        editor.cursor_y = line;
        editor.cursor_x = column;

        self.update_scroll();
    }

    fn next_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }

        self.current_buffer = (self.current_buffer + 1) % self.buffers.len();
    }

    fn previous_buffer(&mut self) {
        if self.buffers.is_empty() {
            return;
        }

        if self.current_buffer == 0 {
            self.current_buffer = self.buffers.len() - 1;
        } else {
            self.current_buffer -= 1;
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
                self.editor_mut().move_left();
                self.update_scroll();
            }

            KeyCode::Char('l') | KeyCode::Right => {
                self.editor_mut().move_right();
                self.update_scroll();
            }

            KeyCode::Char('j') | KeyCode::Down => {
                self.editor_mut().move_down();
                self.update_scroll();
            }

            KeyCode::Char('k') | KeyCode::Up => {
                self.editor_mut().move_up();
                self.update_scroll();
            }

            KeyCode::Char('u') => {
                self.editor_mut().undo();
            }

            KeyCode::Char('y') => {
                self.editor_mut().redo();
            }

            KeyCode::Char(']') => {
                self.next_buffer();
            }

            KeyCode::Char('[') => {
                self.previous_buffer();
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
                self.editor_mut().insert_char(c);

                self.update_scroll();
            }

            KeyCode::Enter => {
                self.editor_mut().insert_newline();

                self.update_scroll();
            }

            KeyCode::Backspace => {
                self.editor_mut().backspace();

                self.update_scroll();
            }

            KeyCode::Tab => {
                self.editor_mut().insert_tab();

                self.update_scroll();
            }
            KeyCode::Left => {
                self.editor_mut().move_left();

                self.update_scroll();
            }

            KeyCode::Right => {
                self.editor_mut().move_right();

                self.update_scroll();
            }

            KeyCode::Up => {
                self.editor_mut().move_up();

                self.update_scroll();
            }

            KeyCode::Down => {
                self.editor_mut().move_down();

                self.update_scroll();
            }

            _ => {}
        }
    }

    pub fn open_buffer(&mut self, path: PathBuf) {
        self.buffers.push(Buffer::new(Some(path)));

        self.current_buffer = self.buffers.len() - 1;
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
                if let Some(path) = self.buffers[self.current_buffer].path.clone() {
                    let _ = self.editor_mut().save(&path);
                }
            }

            "q" => {
                if self.editor().modified {
                    self.notify("No write since last change", Level::Warning);
                } else {
                    self.running = false;
                }
            }

            "q!" => {
                self.running = false;
            }

            "wq" => {
                if let Some(path) = self.buffers[self.current_buffer].path.clone() {
                    let _ = self.editor_mut().save(&path);
                }

                self.running = false;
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
}
