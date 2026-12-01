use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, DeleteTarget, Modal};
use crate::format::format_bytes;
use crate::input::{InputMode, PendingOp, TextInput};
use crate::ui::theme::{
    ACCENT_BLUE, ACCENT_CYAN, ACCENT_GREEN, ACCENT_MAGENTA, ACCENT_RED, ACCENT_YELLOW, BG_DARK,
    BG_HIGHLIGHT, FG_MUTED, FG_PRIMARY, FG_SECONDARY,
};

pub fn render(f: &mut Frame, app: &App) {
    let modal = match &app.modal {
        Some(m) => m,
        None => return,
    };

    match modal {
        Modal::HostSwitcher {
            cursor,
            custom_input,
            entering_custom,
        } => render_host_switcher(f, app, *cursor, custom_input, *entering_custom),
        Modal::Search { input } => render_search(f, input),
        Modal::QuickAddTask {
            task_input,
            section_input,
            focus_section,
        } => render_quick_add(f, task_input, section_input, *focus_section),
        Modal::ProjectForm {
            id,
            name_input,
            desc_input,
            focus_desc,
        } => render_project_form(f, id.is_some(), name_input, desc_input, *focus_desc),
        Modal::TodoListForm {
            id,
            title_input,
            project_choice_idx,
            pinned,
            focus_field,
        } => render_todo_list_form(
            f,
            app,
            id.is_some(),
            title_input,
            *project_choice_idx,
            *pinned,
            *focus_field,
        ),
        Modal::ConfirmDelete { target } => render_confirm_delete(f, target),
        Modal::Attachments {
            cursor,
            upload_input,
            dest_input,
        } => render_attachments(
            f,
            app,
            *cursor,
            upload_input.as_ref(),
            dest_input.as_ref(),
        ),
        Modal::Help => render_help(f, app.config.allow_host_switcher),
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn modal_block(title: &str, border_color: ratatui::style::Color) -> Block<'_> {
    Block::default()
        .title(Span::styled(
            title,
            Style::default()
                .fg(border_color)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(BG_DARK))
}

fn mode_badge(input: &TextInput) -> Span<'static> {
    match (input.mode, input.pending) {
        (InputMode::Insert, _) => Span::styled(
            " [INSERT] ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_GREEN)
                .add_modifier(Modifier::BOLD),
        ),
        (InputMode::Normal, PendingOp::Delete) => Span::styled(
            " [NORMAL · d] ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_RED)
                .add_modifier(Modifier::BOLD),
        ),
        (InputMode::Normal, PendingOp::Replace) => Span::styled(
            " [NORMAL · r] ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_RED)
                .add_modifier(Modifier::BOLD),
        ),
        (InputMode::Normal, PendingOp::None) => Span::styled(
            " [NORMAL] ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_MAGENTA)
                .add_modifier(Modifier::BOLD),
        ),
    }
}

fn render_input_spans<'a>(
    prefix: &'a str,
    prefix_style: Style,
    input: &'a TextInput,
    placeholder: &'a str,
    is_focused: bool,
) -> Line<'a> {
    let mut spans = vec![Span::styled(prefix, prefix_style)];

    if !is_focused {
        if input.is_empty() {
            spans.push(Span::styled(placeholder, Style::default().fg(FG_MUTED)));
        } else {
            spans.push(Span::styled(
                input.as_str(),
                Style::default().fg(FG_PRIMARY),
            ));
        }
        return Line::from(spans);
    }

    let cursor_bg = match (input.mode, input.pending) {
        (InputMode::Insert, _) => ACCENT_CYAN,
        (InputMode::Normal, PendingOp::None) => ACCENT_YELLOW,
        (InputMode::Normal, _) => ACCENT_RED,
    };
    let cursor_style = Style::default()
        .fg(BG_DARK)
        .bg(cursor_bg)
        .add_modifier(Modifier::BOLD);
    let text_style = Style::default()
        .fg(FG_PRIMARY)
        .add_modifier(Modifier::BOLD);

    if input.is_empty() {
        spans.push(Span::styled(" ", cursor_style));
        spans.push(Span::styled(placeholder, Style::default().fg(FG_MUTED)));
        return Line::from(spans);
    }

    let chars: Vec<(usize, char)> = input.value.char_indices().collect();
    let len = chars.len();
    let cur = input.cursor.min(len);

    let split_byte = if cur < len {
        chars[cur].0
    } else {
        input.value.len()
    };

    let before = &input.value[..split_byte];
    if !before.is_empty() {
        spans.push(Span::styled(before, text_style));
    }

    if cur < len {
        let ch_start = chars[cur].0;
        let ch_end = if cur + 1 < len {
            chars[cur + 1].0
        } else {
            input.value.len()
        };
        spans.push(Span::styled(&input.value[ch_start..ch_end], cursor_style));
        let after = &input.value[ch_end..];
        if !after.is_empty() {
            spans.push(Span::styled(after, text_style));
        }
    } else {
        spans.push(Span::styled(" ", cursor_style));
    }

    Line::from(spans)
}

fn render_host_switcher(
    f: &mut Frame,
    app: &App,
    cursor: usize,
    custom_input: &TextInput,
    entering_custom: bool,
) {
    let area = centered_rect(60, 45, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Switch Doer Host URL ", ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        format!("Current Active Host: {}", app.config.base_url),
        Style::default()
            .fg(ACCENT_CYAN)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Preset Hosts:",
        Style::default().fg(FG_SECONDARY),
    )));

    for (i, preset) in app.preset_hosts.iter().enumerate() {
        let is_sel = !entering_custom && cursor == i;
        let prefix = if is_sel { " ▶ " } else { "   " };
        let style = if is_sel {
            Style::default()
                .fg(ACCENT_YELLOW)
                .bg(BG_HIGHLIGHT)
                .add_modifier(Modifier::BOLD)
        } else if *preset == app.config.base_url {
            Style::default().fg(ACCENT_GREEN)
        } else {
            Style::default().fg(FG_PRIMARY)
        };
        let active_mark = if *preset == app.config.base_url {
            " (active)"
        } else {
            ""
        };
        lines.push(Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(preset.as_str(), style),
            Span::styled(active_mark, Style::default().fg(ACCENT_GREEN)),
        ]));
    }

    lines.push(Line::from(""));
    let custom_sel = entering_custom || cursor == app.preset_hosts.len();
    let custom_prefix = if custom_sel {
        " ▶ Custom URL: "
    } else {
        "   Custom URL: "
    };
    let custom_style = if custom_sel {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_PRIMARY)
    };

    lines.push(render_input_spans(
        custom_prefix,
        custom_style,
        custom_input,
        "(type URL e.g. http://localhost:3010)",
        entering_custom,
    ));

    lines.push(Line::from(""));
    let mut hint_spans = vec![Span::styled(
        "Keys: ↑/↓: preset | Tab: custom | Enter: apply | Esc: close",
        Style::default().fg(FG_MUTED),
    )];
    if entering_custom {
        hint_spans.push(Span::raw(" "));
        hint_spans.push(mode_badge(custom_input));
    }
    lines.push(Line::from(hint_spans));

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_search(f: &mut Frame, input: &TextInput) {
    let area = centered_rect(52, 22, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Search Todo Lists ", ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let lines = vec![
        Line::from(vec![
            Span::styled("Filter query: ", Style::default().fg(FG_SECONDARY)),
            mode_badge(input),
        ]),
        render_input_spans(
            " / ",
            Style::default().fg(ACCENT_CYAN).add_modifier(Modifier::BOLD),
            input,
            "(type keyword...)",
            true,
        ),
        Line::from(""),
        Line::from(Span::styled(
            "Enter: apply | Esc: Normal mode / clear & close",
            Style::default().fg(FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_quick_add(
    f: &mut Frame,
    task_input: &TextInput,
    section_input: &TextInput,
    focus_section: bool,
) {
    let area = centered_rect(60, 32, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Quick Add Task (- [ ]) ", ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let task_style = if !focus_section {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let sec_style = if focus_section {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let active_input = if focus_section {
        section_input
    } else {
        task_input
    };

    let lines = vec![
        Line::from(Span::styled("Task description:", task_style)),
        render_input_spans(
            " - [ ] ",
            Style::default().fg(ACCENT_GREEN).add_modifier(Modifier::BOLD),
            task_input,
            "(enter task text)",
            !focus_section,
        ),
        Line::from(""),
        Line::from(Span::styled("Section header (optional):", sec_style)),
        render_input_spans(
            " ## ",
            Style::default().fg(ACCENT_CYAN).add_modifier(Modifier::BOLD),
            section_input,
            "(leave blank to append to end)",
            focus_section,
        ),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Tab: switch | Enter: append | Esc: Normal / close ",
                Style::default().fg(FG_MUTED),
            ),
            mode_badge(active_input),
        ]),
    ];

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_project_form(
    f: &mut Frame,
    is_edit: bool,
    name: &TextInput,
    desc: &TextInput,
    focus_desc: bool,
) {
    let area = centered_rect(60, 34, f.area());
    f.render_widget(Clear, area);

    let title = if is_edit {
        " Edit Project "
    } else {
        " New Project "
    };
    let block = modal_block(title, ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let name_style = if !focus_desc {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let desc_style = if focus_desc {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let active_input = if focus_desc { desc } else { name };

    let lines = vec![
        Line::from(Span::styled("Project Name:", name_style)),
        render_input_spans(
            " > ",
            Style::default()
                .fg(ACCENT_MAGENTA)
                .add_modifier(Modifier::BOLD),
            name,
            "(required)",
            !focus_desc,
        ),
        Line::from(""),
        Line::from(Span::styled("Description (optional):", desc_style)),
        render_input_spans(
            " > ",
            Style::default()
                .fg(ACCENT_MAGENTA)
                .add_modifier(Modifier::BOLD),
            desc,
            "(optional)",
            focus_desc,
        ),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "Tab: switch | Enter: save | Esc: Normal / close ",
                Style::default().fg(FG_MUTED),
            ),
            mode_badge(active_input),
        ]),
    ];

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_todo_list_form(
    f: &mut Frame,
    app: &App,
    is_edit: bool,
    title_input: &TextInput,
    project_idx: usize,
    pinned: bool,
    focus_field: usize,
) {
    let area = centered_rect(65, 38, f.area());
    f.render_widget(Clear, area);

    let title = if is_edit {
        " Edit Todo List "
    } else {
        " New Todo List "
    };
    let block = modal_block(title, ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let title_style = if focus_field == 0 {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let proj_style = if focus_field == 1 {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_PRIMARY)
    };

    let pin_style = if focus_field == 2 {
        Style::default()
            .fg(ACCENT_YELLOW)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_SECONDARY)
    };

    let proj_label = if project_idx == 0 {
        "None (Standalone)".to_string()
    } else if let Some(p) = app.projects.get(project_idx - 1) {
        p.name.clone()
    } else {
        "None".to_string()
    };

    let mut footer_spans = vec![Span::styled(
        "Tab: switch | Enter: save | Esc: Normal / close",
        Style::default().fg(FG_MUTED),
    )];
    if focus_field == 0 {
        footer_spans.push(Span::raw(" "));
        footer_spans.push(mode_badge(title_input));
    }

    let lines = vec![
        Line::from(Span::styled("Title:", title_style)),
        render_input_spans(
            " > ",
            Style::default().fg(ACCENT_CYAN).add_modifier(Modifier::BOLD),
            title_input,
            "(enter title)",
            focus_field == 0,
        ),
        Line::from(""),
        Line::from(Span::styled("Project (use ←/→ to change):", proj_style)),
        Line::from(vec![
            Span::styled(" [◄ ", Style::default().fg(ACCENT_MAGENTA)),
            Span::styled(proj_label, proj_style),
            Span::styled(" ►]", Style::default().fg(ACCENT_MAGENTA)),
        ]),
        Line::from(""),
        Line::from(Span::styled("Pin status (Space to toggle):", pin_style)),
        Line::from(vec![Span::styled(
            if pinned {
                " [x] ★ Pinned"
            } else {
                " [ ] Unpinned"
            },
            if pinned {
                Style::default()
                    .fg(ACCENT_YELLOW)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG_SECONDARY)
            },
        )]),
        Line::from(""),
        Line::from(footer_spans),
    ];

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_confirm_delete(f: &mut Frame, target: &DeleteTarget) {
    let area = centered_rect(50, 22, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Confirm Deletion ", ACCENT_RED);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let desc = match target {
        DeleteTarget::Project(p) => format!("Project: \"{}\"", p.name),
        DeleteTarget::TodoList(tl) => format!("Todo List: \"{}\"", tl.title),
        DeleteTarget::Attachment { filename, .. } => format!("Attachment: \"{}\"", filename),
    };

    let lines = vec![
        Line::from(Span::styled(
            "Are you sure you want to permanently delete this?",
            Style::default().fg(ACCENT_RED).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(desc, Style::default().fg(FG_PRIMARY))),
        Line::from(""),
        Line::from(Span::styled(
            "y / Enter: delete | n / Esc: cancel",
            Style::default().fg(FG_MUTED),
        )),
    ];

    f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
}

fn render_attachments(
    f: &mut Frame,
    app: &App,
    cursor: usize,
    upload_input: Option<&TextInput>,
    dest_input: Option<&TextInput>,
) {
    let area = centered_rect(70, 50, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Attachments ", ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(upload_path) = upload_input {
        let lines = vec![
            Line::from(vec![
                Span::styled(
                    "Upload File to Current Todo List: ",
                    Style::default()
                        .fg(ACCENT_BLUE)
                        .add_modifier(Modifier::BOLD),
                ),
                mode_badge(upload_path),
            ]),
            Line::from(""),
            render_input_spans(
                "Path: ",
                Style::default().fg(FG_SECONDARY),
                upload_path,
                "(type absolute or relative file path...)",
                true,
            ),
            Line::from(""),
            Line::from(Span::styled(
                "Enter: upload | Esc: Normal / cancel",
                Style::default().fg(FG_MUTED),
            )),
        ];
        f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
        return;
    }

    if let Some(dest_path) = dest_input {
        let lines = vec![
            Line::from(vec![
                Span::styled(
                    "Save Attachment to Disk: ",
                    Style::default()
                        .fg(ACCENT_GREEN)
                        .add_modifier(Modifier::BOLD),
                ),
                mode_badge(dest_path),
            ]),
            Line::from(""),
            render_input_spans(
                "Destination: ",
                Style::default().fg(FG_SECONDARY),
                dest_path,
                "(enter destination path...)",
                true,
            ),
            Line::from(""),
            Line::from(Span::styled(
                "Enter: download | Esc: Normal / cancel",
                Style::default().fg(FG_MUTED),
            )),
        ];
        f.render_widget(Paragraph::new(lines).style(Style::default().bg(BG_DARK)), inner);
        return;
    }

    let attachments = app
        .current_todo_list
        .as_ref()
        .map(|d| d.attachments.clone())
        .unwrap_or_default();

    let mut items = Vec::new();

    if attachments.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "  (no attachments on this todo list — press 'u' to upload a file)",
            Style::default().fg(FG_MUTED),
        ))));
    } else {
        for (i, att) in attachments.iter().enumerate() {
            let is_sel = cursor == i;
            let prefix = if is_sel { " ▶ " } else { "   " };
            let style = if is_sel {
                Style::default()
                    .fg(ACCENT_YELLOW)
                    .bg(BG_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(FG_PRIMARY)
            };

            let size_str = format_bytes(att.byte_size);
            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("{:<30} ", att.filename), style),
                Span::styled(format!("{:>10} ", size_str), Style::default().fg(ACCENT_CYAN)),
                Span::styled(
                    att.content_type.as_deref().unwrap_or("unknown"),
                    Style::default().fg(FG_MUTED),
                ),
            ]);
            items.push(ListItem::new(line));
        }
    }

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)])
        .split(inner);

    f.render_widget(List::new(items).style(Style::default().bg(BG_DARK)), layout[0]);

    let footer = Paragraph::new(Line::from(Span::styled(
        "Keys: j/k: select | u: upload file | s: save to disk | y: copy URL | d: delete | Esc: close",
        Style::default().fg(FG_MUTED),
    )))
    .style(Style::default().bg(BG_DARK));
    f.render_widget(footer, layout[1]);
}

fn render_help(f: &mut Frame, allow_switch: bool) {
    let area = centered_rect(75, 78, f.area());
    f.render_widget(Clear, area);

    let block = modal_block(" Keyboard Shortcuts & Help ", ACCENT_BLUE);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let host_line = if allow_switch {
        Line::from("  H / u          Switch Host URL presets or enter custom URL")
    } else {
        Line::from("  H / u          [Locked by DOER_REMOTE_URL] (pass --allow-switch to enable)")
    };

    let lines = vec![
        Line::from(Span::styled(
            "Navigation & Focus",
            Style::default()
                .fg(ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  1, 2, 3        Direct focus to pane 1 (Sidebar), 2 (Todo Lists), 3 (Detail)"),
        Line::from("  Tab / BackTab  Cycle focus forward / backward between panes"),
        Line::from("  h / l          Move focus left / right"),
        Line::from("  j / k          Move selection down / up in focused pane"),
        Line::from("  Enter          Enter pane 2 from sidebar, or pane 3 from todo list"),
        Line::from(""),
        Line::from(Span::styled(
            "Detail & Checklist Interaction (Pane 3)",
            Style::default()
                .fg(ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  j / k          Navigate between checklist items (auto-scrolls view)"),
        Line::from("  Space / Enter  Toggle active checklist item [ ] ⇄ [x]"),
        Line::from("  a              Quick-add new task (- [ ]) to list (optional header)"),
        Line::from("  E              Open markdown body in external $EDITOR (nano/vi/etc)"),
        Line::from("  J / K          Scroll detail document view down / up"),
        Line::from("  g / G          Jump to top / bottom of detail document"),
        Line::from("  y              Yank active task text (or title) to system clipboard"),
        Line::from("  Y              Yank entire markdown body to system clipboard"),
        Line::from(""),
        Line::from(Span::styled(
            "Management & Modals",
            Style::default()
                .fg(ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )),
        host_line,
        Line::from("  /              Search & filter todo lists in real-time"),
        Line::from("  n              Create New Project (in pane 1) or Todo List (in pane 2/3)"),
        Line::from("  e              Edit metadata of selected Project or Todo List"),
        Line::from("  d              Delete selected Project, Todo List, or Attachment"),
        Line::from("  p              Toggle pinned status of selected Todo List"),
        Line::from("  K / J          Reorder pinned items up / down (in Pinned scope)"),
        Line::from("  A              Open attachments manager modal"),
        Line::from("  r              Refresh data from server"),
        Line::from("  ?              Open this help dialog"),
        Line::from("  q              Quit application (or Esc to close dialogs)"),
        Line::from(""),
        Line::from(Span::styled(
            "Modal Text Editing (Vim Motions)",
            Style::default()
                .fg(ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("  Esc            Insert → Normal mode; in Normal mode, closes modal"),
        Line::from("  i / a / I / A  Enter Insert mode (before, after, start, end of line)"),
        Line::from("  h / l / 0 / $  Normal motions: left, right, start, end (or arrows/Home/End)"),
        Line::from("  w / b          Normal motions: next word / previous word"),
        Line::from("  x / r<c> / D   Delete char, replace char, delete to end of line"),
        Line::from("  dd/dw/db/d$/d0 Delete line, word forward, word backward, to end, to start"),
    ];

    f.render_widget(
        Paragraph::new(lines)
            .style(Style::default().fg(FG_PRIMARY).bg(BG_DARK))
            .wrap(Wrap { trim: false }),
        inner,
    );
}
