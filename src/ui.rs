use std::io::stdout;

use crossterm::{cursor::SetCursorStyle, execute};

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{app::App, mode::Mode, notification::Level, syntax::highlight::Highlight};

fn highlight_line(app: &App, line_index: usize, text: &str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();

    let mut highlights: Vec<(usize, usize, Highlight)> = app
        .editor()
        .highlights
        .iter()
        .filter(|(line, _, _, _)| *line == line_index)
        .map(|(_, col, len, kind)| (*col, *len, kind.clone()))
        .collect();

    highlights.sort_by_key(|(col, _, _)| *col);

    let mut cursor = 0;

    for (start, length, highlight) in highlights {
        if start > cursor {
            spans.push(Span::raw(text[cursor..start].to_string()));
        }

        let end = (start + length).min(text.len());

        let is_search = app
            .search_matches
            .iter()
            .any(|(line, col)| *line == line_index && *col == start);

        let style = if is_search {
            Style::default().fg(Color::Black).bg(Color::Yellow)
        } else {
            Style::default().fg(highlight.color())
        };

        spans.push(Span::styled(text[start..end].to_string(), style));

        cursor = end;
    }

    if cursor < text.len() {
        spans.push(Span::raw(text[cursor..].to_string()));
    }

    spans
}

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let editor_block = Block::default().borders(Borders::ALL).title("BEdit");

    let inner = editor_block.inner(chunks[0]);

    frame.render_widget(editor_block, chunks[0]);

    let editor_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(5), Constraint::Min(1)])
        .split(inner);

    let height = editor_chunks[1].height as usize;

    let width = editor_chunks[1].width as usize;

    app.viewport_height = height;
    app.viewport_width = width;

    let start = app.editor().scroll_y;

    let end = (start + height).min(app.editor().buffer.len_lines());

    let lines = (start..end)
        .map(|i| {
            let text = app.editor().buffer.line(i).to_string();

            Line::from(highlight_line(app, i, &text))
        })
        .collect::<Vec<_>>();

    let numbers = (start..end)
        .map(|i| {
            let style = if i == app.editor().cursor_y {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            Line::from(Span::styled(format!("{:>4} ", i + 1), style))
        })
        .collect::<Vec<_>>();

    frame.render_widget(Paragraph::new(numbers), editor_chunks[0]);

    frame.render_widget(Paragraph::new(lines), editor_chunks[1]);

    match app.mode {
        Mode::Insert => {
            execute!(stdout(), SetCursorStyle::SteadyUnderScore).unwrap();
        }

        _ => {
            execute!(stdout(), SetCursorStyle::SteadyBlock).unwrap();
        }
    }

    if app.mode != Mode::Command && app.mode != Mode::Search {
        let x =
            editor_chunks[1].x + app.editor().cursor_x.saturating_sub(app.editor().scroll_x) as u16;

        let y =
            editor_chunks[1].y + app.editor().cursor_y.saturating_sub(app.editor().scroll_y) as u16;

        frame.set_cursor_position((x, y));
    }

    let (mode, color) = match app.mode {
        Mode::Normal => ("NORMAL", Color::Blue),

        Mode::Insert => ("INSERT", Color::Green),

        Mode::Command => ("COMMAND", Color::Yellow),

        Mode::Search => ("SEARCH", Color::Cyan),
    };

    let modified = if app.editor().modified { " [+]" } else { "" };

    let file = app.buffers[app.current_buffer]
        .path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or("[No Name]".into());

    let status = Line::from(vec![
        Span::styled(mode, Style::default().fg(color)),
        Span::raw(format!(
            " | {}{} | {} | Ln {}, Col {}",
            file,
            modified,
            app.editor().language_name,
            app.editor().cursor_y + 1,
            app.editor().cursor_x + 1
        )),
    ]);

    frame.render_widget(Paragraph::new(status), chunks[1]);

    if app.mode == Mode::Command {
        popup_command(frame, area, app);
    }

    if app.mode == Mode::Search {
        popup_search(frame, area, app);
    }

    if let Some(notification) = &app.notification {
        let popup = Paragraph::new(notification.message.clone()).block(
            Block::default()
                .borders(Borders::ALL)
                .title("BEdit")
                .border_style(Style::default().fg(match notification.level {
                    Level::Info => Color::Green,

                    Level::Warning => Color::Yellow,

                    Level::Error => Color::Red,
                })),
        );

        frame.render_widget(
            popup,
            Rect {
                x: area.x + 2,
                y: area.y + 2,
                width: 30,
                height: 3,
            },
        );
    }
}

fn popup_command(frame: &mut Frame, area: Rect, app: &App) {
    let rect = Rect {
        x: area.width / 4,
        y: area.height / 2,
        width: area.width / 2,
        height: 3,
    };

    frame.render_widget(
        Paragraph::new(format!(":{}", app.command))
            .block(Block::default().borders(Borders::ALL).title("Command")),
        rect,
    );
}

fn popup_search(frame: &mut Frame, area: Rect, app: &App) {
    let rect = Rect {
        x: area.width / 4,
        y: area.height / 2,
        width: area.width / 2,
        height: 3,
    };

    frame.render_widget(
        Paragraph::new(format!("/{}", app.search))
            .block(Block::default().borders(Borders::ALL).title("Search")),
        rect,
    );
}
