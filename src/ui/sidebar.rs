use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem},
    Frame,
};

use crate::app::{App, Pane};
use crate::ui::theme::{ACCENT_BLUE, ACCENT_YELLOW, BG_HIGHLIGHT, BG_MAIN, FG_MUTED, FG_PRIMARY, FG_SECONDARY};

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_pane == Pane::Sidebar;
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

    let mut items = Vec::new();

    // Virtual Scopes
    let scopes = [
        ("All", app.stats.total_todo_lists),
        ("★ Pinned", app.stats.pinned_todo_lists),
        ("Standalone", app.stats.standalone_todo_lists),
    ];

    for (i, (label, count)) in scopes.iter().enumerate() {
        let is_selected = app.sidebar_selected == i;
        let prefix = if is_selected { "▶ " } else { "  " };

        let style = if is_selected {
            Style::default()
                .fg(ACCENT_YELLOW)
                .bg(BG_HIGHLIGHT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(FG_PRIMARY)
        };

        let count_str = format!("({})", count);
        let line = Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(format!("{:<14}", label), style),
            Span::styled(count_str, Style::default().fg(FG_MUTED)),
        ]);
        items.push(ListItem::new(line));
    }

    // Divider
    items.push(ListItem::new(Line::from(Span::styled(
        " ───────────────────────",
        Style::default().fg(FG_MUTED),
    ))));

    // Projects Header
    items.push(ListItem::new(Line::from(Span::styled(
        "  PROJECTS",
        Style::default()
            .fg(FG_MUTED)
            .add_modifier(Modifier::BOLD),
    ))));

    if app.projects.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   (no projects)",
            Style::default().fg(FG_MUTED),
        ))));
    } else {
        for (idx, proj) in app.projects.iter().enumerate() {
            let actual_idx = idx + 3;
            let is_selected = app.sidebar_selected == actual_idx;
            let prefix = if is_selected { "▶ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .fg(ACCENT_YELLOW)
                    .bg(BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG_PRIMARY)
            };

            let count_str = format!("({})", proj.todo_lists_count);
            let name_truncated = if proj.name.chars().count() > 14 {
                let s: String = proj.name.chars().take(13).collect();
                format!("{}…", s)
            } else {
                proj.name.clone()
            };

            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("{:<14}", name_truncated), style),
                Span::styled(count_str, Style::default().fg(FG_MUTED)),
            ]);
            items.push(ListItem::new(line));
        }
    }

    // Divider
    items.push(ListItem::new(Line::from(Span::styled(
        " ───────────────────────",
        Style::default().fg(FG_MUTED),
    ))));

    // Pinned Header
    items.push(ListItem::new(Line::from(Span::styled(
        "  PINNED",
        Style::default()
            .fg(FG_MUTED)
            .add_modifier(Modifier::BOLD),
    ))));

    if app.pinned_todo_lists.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   (no pinned lists)",
            Style::default().fg(FG_MUTED),
        ))));
    } else {
        for (idx, tl) in app.pinned_todo_lists.iter().enumerate() {
            let actual_idx = 3 + app.projects.len() + idx;
            let is_selected = app.sidebar_selected == actual_idx;
            let prefix = if is_selected { "▶ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .fg(ACCENT_YELLOW)
                    .bg(BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG_PRIMARY)
            };

            let char_count = tl.title.chars().count();
            let name_truncated = if char_count > 22 {
                let s: String = tl.title.chars().take(21).collect();
                format!("{}…", s)
            } else {
                tl.title.clone()
            };

            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(name_truncated, style),
            ]);
            items.push(ListItem::new(line));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(BG_MAIN))
        .title(Span::styled(" [1] Scopes & Projects ", title_style));

    let list = List::new(items).block(block).style(Style::default().bg(BG_MAIN));
    f.render_widget(list, area);
}
