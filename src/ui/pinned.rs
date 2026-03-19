//! Pinned addresses tab rendering.

use crate::app::{App, InputMode};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};

use super::{C_ACCENT, C_BG, C_DIM, C_GREEN, C_PANEL, C_SELECTED, C_WHITE, C_YELLOW, base_block};

pub(super) fn draw_pinned(f: &mut Frame, app: &App, area: Rect) {
    let [inner] = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .areas(area);

    if app.pinned.is_empty() {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  No pinned addresses yet.",
                    Style::default().fg(C_DIM),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "  Go to Results tab, select an address, then press Enter to pin it.",
                    Style::default().fg(C_DIM),
                )),
            ])
            .block(base_block("Pinned Addresses", false)),
            inner,
        );
        return;
    }

    let show_input = matches!(app.input_mode, InputMode::PinnedWrite | InputMode::PinnedRename);

    let (list_area, input_area_opt) = if show_input {
        let c = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(5)])
            .split(inner);
        (c[0], Some(c[1]))
    } else {
        (inner, None)
    };

    if let Some(ia) = input_area_opt {
        let (title, fg) = match app.input_mode {
            InputMode::PinnedWrite => (" Write Value  [Enter] Confirm  [Esc] Cancel ", C_GREEN),
            InputMode::PinnedRename => (" Rename Label  [Enter] Confirm  [Esc] Cancel ", C_YELLOW),
            _ => ("", C_WHITE),
        };
        f.render_widget(
            Paragraph::new(format!("  › {}█", app.input_buf))
                .style(Style::default().fg(fg))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(fg))
                        .title(Span::styled(
                            title,
                            Style::default().fg(fg).add_modifier(Modifier::BOLD),
                        ))
                        .style(Style::default().bg(C_PANEL)),
                ),
            ia,
        );
    }

    // Borders + header consume 4 rows.
    let visible = list_area.height.saturating_sub(4) as usize;
    let start = app.pinned_scroll;
    let end = (start + visible).min(app.pinned.len());

    let header = Row::new(vec![
        Cell::from(Span::styled(
            "Label",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Address",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Type",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Value",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
    ])
    .style(Style::default().bg(C_BG))
    .height(1);

    let rows: Vec<Row> = app.pinned[start..end]
        .iter()
        .enumerate()
        .map(|(rel, entry)| {
            let selected = (start + rel) == app.pinned_selected;
            let bg = if selected { C_SELECTED } else { C_PANEL };
            Row::new(vec![
                Cell::from(Span::styled(
                    entry.label.clone(),
                    Style::default()
                        .fg(if selected { C_YELLOW } else { C_WHITE })
                        .bg(bg)
                        .add_modifier(if selected {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                )),
                Cell::from(Span::styled(
                    format!("0x{:016x}", entry.addr),
                    Style::default().fg(if selected { C_ACCENT } else { C_DIM }).bg(bg),
                )),
                Cell::from(Span::styled(
                    entry.scan_type.label(),
                    Style::default().fg(C_DIM).bg(bg),
                )),
                Cell::from(Span::styled(
                    entry.display_value(),
                    Style::default()
                        .fg(if selected { C_GREEN } else { C_WHITE })
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                )),
            ])
            .style(Style::default().bg(bg))
            .height(1)
        })
        .collect();

    let title = format!(
        "Pinned Addresses  {}/{}  [Ctrl+W] Write  [Ctrl+R] Refresh  [Ctrl+N] Rename  [Del] Unpin",
        if app.pinned.is_empty() {
            0
        } else {
            app.pinned_selected + 1
        },
        app.pinned.len()
    );

    f.render_widget(
        Table::new(
            rows,
            [
                Constraint::Min(24),
                Constraint::Length(20),
                Constraint::Length(6),
                Constraint::Length(16),
            ],
        )
        .header(header)
        .block(base_block(&title, true)),
        list_area,
    );
}
