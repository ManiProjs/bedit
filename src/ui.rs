use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crossterm::cursor::SetCursorStyle;
use crossterm::execute;
use std::io::stdout;

use crate::{app::App, mode::Mode};

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    // Editor
    let editor =
        Paragraph::new(app.editor.buffer.to_string()).block(Block::bordered().title("BEdit"));

    frame.render_widget(editor, chunks[0]);

    // Cursor
    let cursor_x = chunks[0].x + app.editor.cursor_x as u16 + 1;

    let cursor_y = chunks[0].y + app.editor.cursor_y as u16 + 1;

    match app.mode {
        Mode::Insert => {
            execute!(stdout(), SetCursorStyle::SteadyUnderScore).unwrap();
        }

        Mode::Normal => {
            execute!(stdout(), SetCursorStyle::SteadyBlock).unwrap();
        }

        Mode::Command => {
            execute!(stdout(), SetCursorStyle::SteadyBlock).unwrap();
        }
    }

    frame.set_cursor_position((cursor_x, cursor_y));

    // Status bar
    let (mode, color) = match app.mode {
        Mode::Normal => ("NORMAL", Color::Blue),
        Mode::Insert => ("INSERT", Color::Green),
        Mode::Command => ("COMMAND", Color::Yellow),
    };

    let modified = if app.editor.modified { " [+]" } else { "" };

    let status = Line::from(vec![
        Span::styled(mode, Style::default().fg(color)),
        Span::raw(format!(
            "{} | {}{} | Ln {}, Col {}",
            app.editor.cursor_y + 1,
            app.editor.cursor_x + 1,
            app.editor.buffer.len_chars(),
            app.file_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "[No Name]".into()),
            modified,
        )),
    ]);

    frame.render_widget(Paragraph::new(status), chunks[1]);

    // Command palette
    if app.mode == Mode::Command {
        let width = area.width * 40 / 100;
        let height = 3;

        let palette = Rect {
            x: area.x + (area.width - width) / 2,
            y: area.y + (area.height - height) / 2,
            width,
            height,
        };

        let command = Paragraph::new(format!(":{}", app.command)).block(
            Block::default()
                .borders(Borders::ALL)
                .title("Command")
                .border_style(Style::default().fg(Color::Yellow)),
        );

        frame.render_widget(command, palette);
    }
}
