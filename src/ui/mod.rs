pub mod detail;
pub mod modals;
pub mod sidebar;
pub mod theme;
pub mod todo_list;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};
use unicode_width::UnicodeWidthStr;

use crate::app::{App, Pane};
use theme::{ACCENT_BLUE, ACCENT_GREEN, ACCENT_RED, ACCENT_YELLOW, BG_DARK, BG_MAIN, FG_MUTED, FG_SECONDARY};

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG_MAIN)), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    render_header(f, app, chunks[0]);

    // 3-Pane Body
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(28),
            Constraint::Percentage(38),
            Constraint::Min(0),
        ])
        .split(chunks[1]);

    sidebar::render(f, app, body_chunks[0]);
    todo_list::render(f, app, body_chunks[1]);
    detail::render(f, app, body_chunks[2]);

    render_footer(f, app, chunks[2]);

    // Modals overlay
    modals::render(f, app);
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let host_badge = format!(" [Host: {}] ", app.config.base_url);
    let stats = &app.stats;
    let stats_text = format!(
        "Lists: {} (★ {}) · Projects: {} · Attachments: {}",
        stats.total_todo_lists, stats.pinned_todo_lists, stats.total_projects, stats.total_attachments
    );

    let mut spans = vec![
        Span::styled(
            " \u{e69c} DOER ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_BLUE)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            host_badge,
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
    ];

    if app.config.allow_host_switcher {
        spans.push(Span::styled(" (H to switch) ", Style::default().fg(FG_MUTED)));
    }

    spans.push(Span::styled(
        format!(" · {}", stats_text),
        Style::default().fg(FG_SECONDARY),
    ));

    if let Some(query) = &app.search_query {
        spans.push(Span::styled(
            format!(" · [Filter: \"{}\"] (Esc to clear)", query),
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let p = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(BG_DARK))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(FG_MUTED))
                .style(Style::default().bg(BG_DARK)),
        );
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let status_span = if let Some((msg, is_error)) = &app.status {
        let color = if *is_error { ACCENT_RED } else { ACCENT_GREEN };
        Span::styled(
            format!(" ● {} ", msg),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )
    } else {
        let focus_hint = match app.focused_pane {
            Pane::Sidebar => "Pane 1 (Scopes & Projects): j/k: nav | Enter: open | n: new proj | e: edit | d: del",
            Pane::TodoLists => "Pane 2 (Todo Lists): j/k: nav | Enter: view | p: pin | n: new list | e: edit | d: del",
            Pane::Detail => "Pane 3 (Detail): j/k: checklist cursor | Space/Enter: toggle | a: add task | E: $EDITOR | y: yank",
        };
        Span::styled(format!(" {} ", focus_hint), Style::default().fg(FG_MUTED))
    };

    let key_hints_str = if app.config.allow_host_switcher {
        "1/2/3: panes | /: search | H: host | ?: help | q: quit "
    } else {
        "1/2/3: panes | /: search | ?: help | q: quit "
    };

    let key_hints = Span::styled(key_hints_str, Style::default().fg(FG_MUTED));

    let total_width = area.width as usize;
    let left_len = status_span.content.width();
    let right_len = key_hints.content.width();
    let pad = total_width.saturating_sub(left_len + right_len);

    let line = Line::from(vec![
        status_span,
        Span::raw(" ".repeat(pad)),
        key_hints,
    ]);

    f.render_widget(Paragraph::new(line).style(Style::default().bg(BG_DARK)), area);
}
