use std::path::PathBuf;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

use ratatui::DefaultTerminal;

use crate::{editor::Editor, mode::Mode, ui};

#[derive(Debug)]
pub struct App {
    running: bool,
    pub editor: Editor,
    pub mode: Mode,
    pub command: String,
    pub file_path: Option<PathBuf>,
}

impl App {
    pub fn new(file_path: Option<PathBuf>) -> Self {
        Self {
            running: false,
            editor: match &file_path {
                Some(path) => Editor::open(path).unwrap_or_else(|_| Editor::new()),

                None => Editor::new(),
            },
            mode: Mode::Normal,
            command: String::new(),
            file_path,
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;

        while self.running {
            terminal.draw(|frame| {
                ui::render(frame, &mut self);
            })?;

            self.handle_events()?;
        }

        Ok(())
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                self.on_key(key);
            }

            _ => {}
        }

        Ok(())
    }

    fn on_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => self.normal_mode(key),
            Mode::Insert => self.insert_mode(key),
            Mode::Command => self.command_mode(key),
        }
    }

    fn normal_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('i') => {
                self.mode = Mode::Insert;
            }

            KeyCode::Char('h') | KeyCode::Left => {
                self.editor.move_left();
            }

            KeyCode::Char('j') | KeyCode::Down => {
                self.editor.move_down();
            }

            KeyCode::Char('k') | KeyCode::Up => {
                self.editor.move_up();
            }

            KeyCode::Char('l') | KeyCode::Right => {
                self.editor.move_right();
            }

            KeyCode::Char(':') => {
                self.mode = Mode::Command;
                self.command.clear();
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
                self.editor.insert_char(c);
            }

            KeyCode::Enter => {
                self.editor.insert_newline();
            }

            KeyCode::Backspace => {
                self.editor.backspace();
            }

            KeyCode::Left => {
                self.editor.move_left();
            }

            KeyCode::Right => {
                self.editor.move_right();
            }

            KeyCode::Up => {
                self.editor.move_up();
            }

            KeyCode::Down => {
                self.editor.move_down();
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
                    if let Err(err) = self.editor.save(path) {
                        eprintln!("Save failed: {err}");
                    }
                }
            }

            "q" => {
                self.quit();
            }

            "wq" => {
                if let Some(path) = &self.file_path {
                    let _ = self.editor.save(path);
                }

                self.quit();
            }

            _ => {}
        }

        self.command.clear();
        self.mode = Mode::Normal;
    }

    fn quit(&mut self) {
        self.running = false;
    }
}
