// Copyright 2025 Ray Krueger <raykrueger@gmail.com>
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState},
};

use crate::app::{App, AppMode, StatusMessage};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Content
            Constraint::Length(3), // Footer/Search
        ])
        .split(frame.area());

    draw_header(frame, chunks[0], app);
    draw_content(frame, chunks[1], app);

    match app.get_mode() {
        AppMode::Search => draw_search_bar(frame, chunks[2], app),
        AppMode::Normal => draw_footer(frame, chunks[2], app),
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let title = format!("mdless - {}", app.get_file_name());
    let header = Paragraph::new(title)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Markdown Viewer")
                .title_style(Style::default().fg(Color::Cyan)),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(header, area);
}

fn draw_content(frame: &mut Frame, area: Rect, app: &mut App) {
    let watching = app.is_watching();
    // In watch mode the inner column next to the left border is reserved
    // for the change rail, so tracking changes never indents or reflows
    // the body text.
    let rail_width = u16::from(watching);
    app.set_viewport_height(area.height);
    app.set_viewport_width(area.width.saturating_sub(2 + rail_width));
    let search_state = app.get_search_state();
    let change_marker = app.get_change_marker();
    let content = if search_state.is_active && !search_state.results.is_empty() {
        app.get_highlighted_content().clone()
    } else {
        app.get_rendered_content().clone()
    };

    let changed_lines = app.get_changed_lines();

    let scroll_offset = app.get_scroll_offset();

    frame.render_widget(Block::default().borders(Borders::ALL), area);

    let mut text_area = area.inner(ratatui::layout::Margin {
        vertical: 1,
        horizontal: 1,
    });
    if watching {
        text_area.x = text_area.x.saturating_add(1);
        text_area.width = text_area.width.saturating_sub(1);
    }

    let paragraph = Paragraph::new(content)
        .scroll((u16::try_from(scroll_offset).unwrap_or(u16::MAX), 0))
        .wrap(ratatui::widgets::Wrap { trim: true });

    frame.render_widget(paragraph, text_area);

    // Render scrollbar
    let scrollbar = Scrollbar::default()
        .orientation(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));

    let mut scrollbar_state = ScrollbarState::default()
        .content_length(app.get_content_length())
        .position(scroll_offset);

    frame.render_stateful_widget(
        scrollbar,
        area.inner(ratatui::layout::Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );

    if !changed_lines.is_empty() {
        draw_change_rail(
            frame,
            area,
            changed_lines,
            scroll_offset,
            text_area.height as usize,
            change_marker,
        );
    }
}

/// Draw a one-column rail between the left border and the text with a tick
/// for every changed line. Ticks are viewport-relative: a visible change
/// sits on exactly the row of its line and moves with the text while
/// scrolling; changes scrolled past clamp to the top edge, changes below
/// the viewport clamp to the bottom edge. In watch mode the rail column is
/// reserved and text never reaches it; in one-shot mode it briefly overlays
/// the first text column until the marks are cleared.
fn draw_change_rail(
    frame: &mut Frame,
    area: Rect,
    changed_lines: &[usize],
    scroll_offset: usize,
    viewport_rows: usize,
    color: Color,
) {
    let rail_x = area.left() + 1;
    let rail_top = area.top() + 1;
    let rail_height = area.height.saturating_sub(2) as usize; // inside the borders
    if rail_height == 0 {
        return;
    }

    let buffer = frame.buffer_mut();
    for &line_index in changed_lines {
        // Visible lines map 1:1 onto rows below the viewport top; anything
        // else pins to the nearest rail edge. Assumes one row per rendered
        // line, like the scrollbar does; wrapped paragraphs can drift.
        let row = if line_index < scroll_offset {
            0
        } else {
            (line_index - scroll_offset)
                .min(viewport_rows.saturating_sub(1))
                .min(rail_height - 1)
        };
        // LEFT half block: the tick hugs the left border and its cell's
        // empty right half acts as padding before the text column.
        buffer[(rail_x, rail_top + row as u16)]
            .set_char('▌')
            .set_style(Style::default().fg(color));
    }
}

fn draw_search_bar(frame: &mut Frame, area: Rect, app: &App) {
    let search_state = app.get_search_state();

    let search_text = if search_state.results.is_empty() && !search_state.query.is_empty() {
        format!("/{} (no matches)", search_state.query)
    } else if let Some(current_index) = search_state.current_result_index {
        format!(
            "/{} ({}/{})",
            search_state.query,
            current_index + 1,
            search_state.results.len()
        )
    } else {
        format!("/{}", search_state.query)
    };

    let search_color = if search_state.results.is_empty() && !search_state.query.is_empty() {
        Color::Red
    } else {
        Color::Yellow
    };

    let search_bar = Paragraph::new(Line::from(vec![Span::styled(
        search_text,
        Style::default()
            .fg(search_color)
            .add_modifier(Modifier::BOLD),
    )]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Search")
            .title_style(Style::default().fg(Color::Cyan)),
    );

    frame.render_widget(search_bar, area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let (text, color, title) = match app.get_status_message() {
        Some(StatusMessage::Error(msg)) => (msg.clone(), Color::Red, "Error"),
        Some(StatusMessage::Info(msg)) => (msg.clone(), app.get_change_marker(), "Status"),
        None => {
            let search_state = app.get_search_state();
            let help_text = if search_state.is_active && !search_state.results.is_empty() {
                if app.is_watching() {
                    "Press 'q' to quit | '/' to search | 'n'/'N' for next/prev | Watching for file changes..."
                } else {
                    "Press 'q' to quit | '/' to search | 'n'/'N' for next/prev | 'r' to reload"
                }
            } else if app.is_watching() {
                "Press 'q' to quit | ↑/↓ or j/k to scroll | '/' to search | Watching for file changes..."
            } else {
                "Press 'q' to quit | ↑/↓ or j/k to scroll | '/' to search | 'r' to reload"
            };
            let text = if app.get_changed_lines().is_empty() {
                help_text.to_string()
            } else {
                format!("{help_text} | 'c'/'C' next/prev change")
            };
            (text, Color::Gray, "Help")
        }
    };

    let footer = Paragraph::new(Line::from(vec![Span::styled(
        text,
        Style::default().fg(color),
    )]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .title_style(Style::default().fg(Color::Green)),
    );

    frame.render_widget(footer, area);
}
