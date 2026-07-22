use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crossterm::cursor::SetCursorStyle;
use crossterm::execute;
use std::io::stdout;

use crate::{app::App, mode::Mode, notification::Level};

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let editor_area = chunks[0];

    let editor_block = Block::default().borders(Borders::ALL).title("BEdit");

    let inner_area = editor_block.inner(editor_area);

    frame.render_widget(editor_block, editor_area);

    let editor_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(4), Constraint::Min(1)])
        .split(inner_area);

    let editor_height = editor_chunks[1].height as usize;

    let editor_width = editor_chunks[1].width as usize;

    app.viewport_height = editor_height;
    app.viewport_width = editor_width;

    let start = app.editor.scroll_y;

    let end = (start + editor_height).min(app.editor.buffer.len_lines());

    let lines = (start..end)
        .map(|i| {
            let text = app.editor.buffer.line(i).to_string();

            let mut spans = Vec::new();

            let matches: Vec<_> = app
                .search_matches
                .iter()
                .filter(|(line, _)| *line == i)
                .collect();

            if matches.is_empty() || app.search.is_empty() {
                spans.push(Span::raw(text));
            } else {
                let mut last = 0;

                for (_, col) in matches {
                    let col = *col;

                    if col > last {
                        spans.push(Span::raw(text[last..col].to_string()));
                    }

                    spans.push(Span::styled(
                        text[col..col + app.search.len()].to_string(),
                        Style::default().fg(Color::Black).bg(Color::Yellow),
                    ));

                    last = col + app.search.len();
                }

                if last < text.len() {
                    spans.push(Span::raw(text[last..].to_string()));
                }
            }

            Line::from(spans)
        })
        .collect::<Vec<_>>();

    let line_numbers = (start..end)
        .map(|i| {
            let style = if i == app.editor.cursor_y {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };

            Line::from(Span::styled(format!("{:>3} ", i + 1), style))
        })
        .collect::<Vec<_>>();

    frame.render_widget(
        Paragraph::new(line_numbers).style(Style::default().fg(Color::Gray)),
        editor_chunks[0],
    );

    frame.render_widget(Paragraph::new(lines), editor_chunks[1]);

    // Cursor style

    match app.mode {
        Mode::Insert => {
            execute!(stdout(), SetCursorStyle::SteadyUnderScore).unwrap();
        }

        Mode::Normal | Mode::Command | Mode::Search => {
            execute!(stdout(), SetCursorStyle::SteadyBlock).unwrap();
        }
    }

    // Cursor position

    if app.mode != Mode::Command {
        let cursor_x =
            editor_chunks[1].x + app.editor.cursor_x.saturating_sub(app.editor.scroll_x) as u16;

        let cursor_y =
            editor_chunks[1].y + app.editor.cursor_y.saturating_sub(app.editor.scroll_y) as u16;

        frame.set_cursor_position((cursor_x, cursor_y));
    }

    // Status bar

    let (mode, color) = match app.mode {
        Mode::Normal => ("NORMAL", Color::Blue),
        Mode::Insert => ("INSERT", Color::Green),
        Mode::Command => ("COMMAND", Color::Yellow),
        Mode::Search => ("SEARCH", Color::Cyan),
    };

    let modified = if app.editor.modified { " [+]" } else { "" };

    let file_name = app
        .file_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "[No Name]".into());

    let status = Line::from(vec![
        Span::styled(mode, Style::default().fg(color)),
        Span::raw(format!(
            " | {}{} | Ln {}, Col {}",
            file_name,
            modified,
            app.editor.cursor_y + 1,
            app.editor.cursor_x + 1,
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

        frame.set_cursor_position((palette.x + app.command.len() as u16 + 1, palette.y + 1));
    }

    if app.mode == Mode::Search {
        let width = area.width * 40 / 100;
        let height = 3;

        let search_box = Rect {
            x: area.x + (area.width - width) / 2,
            y: area.y + (area.height - height) / 2,
            width,
            height,
        };

        let search = Paragraph::new(format!("/{}", app.search)).block(
            Block::default()
                .borders(Borders::ALL)
                .title("Search")
                .border_style(Style::default().fg(Color::Magenta)),
        );

        frame.render_widget(search, search_box);

        frame.set_cursor_position((search_box.x + app.search.len() as u16 + 1, search_box.y + 1));
    }

    // Notifications

    if let Some(notification) = &app.notification {
        let width = notification.message.len() as u16 + 4;

        let height = 3;

        let notification_area = Rect {
            x: area.x + (area.width - width) / 2,

            y: area.y + 2,

            width,
            height,
        };

        let color = match notification.level {
            Level::Info => Color::Green,
            Level::Warning => Color::Yellow,
            Level::Error => Color::Red,
        };

        let popup = Paragraph::new(notification.message.clone()).block(
            Block::default()
                .borders(Borders::ALL)
                .title("BEdit")
                .border_style(Style::default().fg(color)),
        );

        frame.render_widget(popup, notification_area);
    }
}
