use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, Pane};
use crate::checklist::ChecklistItem;
use crate::format::datetime_compact;
use crate::ui::theme::{
    ACCENT_BLUE, ACCENT_CYAN, ACCENT_GREEN, ACCENT_MAGENTA, ACCENT_YELLOW, BG_HIGHLIGHT, BG_MAIN,
    FG_MUTED, FG_PRIMARY, FG_SECONDARY,
};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Detail;
    let border_color = if is_focused { ACCENT_BLUE } else { FG_MUTED };
    let border_type = if is_focused {
        BorderType::Thick
    } else {
        BorderType::Plain
    };

    let title_style = if is_focused {
        Style::default()
            .fg(ACCENT_BLUE)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(BG_MAIN))
        .title(Span::styled(" [3] Detail & Checklist ", title_style));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let detail = match &app.current_todo_list {
        Some(d) => d,
        None => {
            let empty = Paragraph::new(Line::from(Span::styled(
                "No todo list selected",
                Style::default().fg(FG_MUTED),
            )));
            f.render_widget(empty, inner);
            return;
        }
    };

    // Split inner area into: Header (metadata: 4 lines), Divider (1 line), Body (Min(0))
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

    // Metadata lines
    let mut meta_lines = Vec::new();
    let star = if detail.pinned { " ★ Pinned" } else { "" };
    let proj_name = detail
        .project_name
        .as_deref()
        .unwrap_or("Standalone (no project)");

    meta_lines.push(Line::from(vec![
        Span::styled(
            &detail.title,
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            star,
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    let updated = detail
        .updated_at
        .as_deref()
        .map(datetime_compact)
        .unwrap_or_else(|| "unknown".into());

    let att_text = if detail.attachments_count > 0 {
        format!(" · \u{f0c6} {} files ('A' to view)", detail.attachments_count)
    } else {
        " · \u{f0c6} 0 files ('A' to attach)".to_string()
    };

    meta_lines.push(Line::from(vec![
        Span::styled(
            format!("Project: {}", proj_name),
            Style::default().fg(ACCENT_MAGENTA),
        ),
        Span::styled(format!(" · Updated: {}", updated), Style::default().fg(FG_MUTED)),
        Span::styled(att_text, Style::default().fg(ACCENT_BLUE)),
    ]));

    f.render_widget(Paragraph::new(meta_lines).wrap(Wrap { trim: false }), chunks[0]);

    // Divider
    let divider = Paragraph::new(Line::from(Span::styled(
        "─".repeat(chunks[1].width as usize),
        Style::default().fg(FG_MUTED),
    )));
    f.render_widget(divider, chunks[1]);

    // Body & Checklist
    let body_text = detail.body.as_deref().unwrap_or("");
    let rendered_lines = render_markdown_body(
        body_text,
        &app.checklist_items,
        app.detail_selected_checklist,
        is_focused,
    );

    let scroll_y = app.detail_scroll as u16;
    let body_paragraph = Paragraph::new(rendered_lines)
        .wrap(Wrap { trim: false })
        .scroll((scroll_y, 0));
    f.render_widget(body_paragraph, chunks[2]);
}

fn render_markdown_body<'a>(
    text: &'a str,
    checklist_items: &[ChecklistItem],
    selected_checklist: Option<usize>,
    pane_focused: bool,
) -> Vec<Line<'a>> {
    if text.trim().is_empty() {
        return vec![Line::from(Span::styled(
            "(empty list body — press 'a' to add a task, 'E' to edit in $EDITOR)",
            Style::default().fg(FG_MUTED),
        ))];
    }

    let mut out = Vec::new();
    let mut in_code_block = false;

    for (line_idx_0, raw_line) in text.lines().enumerate() {
        let line_num = line_idx_0 + 1;
        let trimmed = raw_line.trim_start();

        // Check if line is code fence
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_block = !in_code_block;
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default().fg(FG_MUTED),
            )));
            continue;
        }

        if in_code_block {
            out.push(Line::from(Span::styled(
                format!("  {}", raw_line),
                Style::default().fg(ACCENT_GREEN),
            )));
            continue;
        }

        // Check if this line is one of our parsed checklist items
        if let Some(item) = checklist_items.iter().find(|i| i.line_number == line_num) {
            let is_selected_item = selected_checklist == Some(item.index);
            let bullet_cursor = if is_selected_item && pane_focused {
                "▶ "
            } else {
                "  "
            };

            let mark_span = if item.completed {
                Span::styled(
                    "[x] ",
                    Style::default()
                        .fg(ACCENT_GREEN)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(
                    "[ ] ",
                    Style::default()
                        .fg(ACCENT_YELLOW)
                        .add_modifier(Modifier::BOLD),
                )
            };

            let text_style = if is_selected_item && pane_focused {
                Style::default()
                    .fg(FG_PRIMARY)
                    .bg(BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else if item.completed {
                Style::default()
                    .fg(FG_MUTED)
                    .add_modifier(Modifier::CROSSED_OUT)
            } else {
                Style::default().fg(FG_PRIMARY)
            };

            let cursor_style = if is_selected_item && pane_focused {
                Style::default()
                    .fg(ACCENT_YELLOW)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG_MUTED)
            };

            let line = Line::from(vec![
                Span::styled(bullet_cursor, cursor_style),
                Span::styled(item.indent.clone(), Style::default()),
                mark_span,
                Span::styled(item.text.clone(), text_style),
            ]);

            out.push(line);
            continue;
        }

        // Headings
        if trimmed.starts_with("# ") {
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default()
                    .fg(ACCENT_BLUE)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if trimmed.starts_with("## ") {
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default()
                    .fg(ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if trimmed.starts_with("### ") {
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default()
                    .fg(FG_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if trimmed.starts_with('>') {
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default().fg(ACCENT_MAGENTA),
            )));
        } else {
            out.push(Line::from(Span::styled(
                raw_line,
                Style::default().fg(FG_PRIMARY),
            )));
        }
    }

    out
}
