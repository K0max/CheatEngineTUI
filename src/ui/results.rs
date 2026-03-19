//! Results tab rendering.

use crate::app::{App, InputMode};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};

use super::{C_ACCENT, C_BG, C_DIM, C_GREEN, C_PANEL, C_SELECTED, C_WHITE, C_YELLOW, base_block};

pub(super) fn draw_results(f: &mut Frame, app: &App, area: Rect) {
    let show_write = app.input_mode == InputMode::WriteValue;

    let (list_area, write_area_opt) = if show_write {
        let c = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(5)])
            .margin(1)
            .split(area);
        (c[0], Some(c[1]))
    } else {
        let [a] = Layout::default()
            .margin(1)
            .constraints([Constraint::Min(0)])
            .areas(area);
        (a, None)
    };

    if let Some(wa) = write_area_opt {
        f.render_widget(
            Paragraph::new(format!("  New value › {}█", app.input_buf))
                .style(Style::default().fg(C_GREEN))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(C_GREEN))
                        .title(Span::styled(
                            " Write Value  [Enter] Confirm  [Esc] Cancel ",
                            Style::default().fg(C_GREEN).add_modifier(Modifier::BOLD),
                        ))
                        .style(Style::default().bg(C_PANEL)),
                ),
            wa,
        );
    }

    if app.scan_results.is_empty() {
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  No results yet. Go to Scan tab and search for a value.",
                    Style::default().fg(C_DIM),
                )),
            ])
            .block(base_block("Results", false)),
            list_area,
        );
        return;
    }

    // Borders + header consume 4 rows.
    let visible = list_area.height.saturating_sub(4) as usize;
    let start = app.results_scroll;
    let end = (start + visible).min(app.scan_results.len());

    let header = Row::new(vec![
        Cell::from(Span::styled(
            "Address",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Value",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Type",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Region",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
    ])
    .style(Style::default().bg(C_BG))
    .height(1);

    let rows: Vec<Row> = app.scan_results[start..end]
        .iter()
        .enumerate()
        .map(|(rel, r)| {
            let selected = (start + rel) == app.results_selected;
            let bg = if selected { C_SELECTED } else { C_PANEL };
            Row::new(vec![
                Cell::from(Span::styled(
                    format!("0x{:016x}", r.addr),
                    Style::default().fg(if selected { C_YELLOW } else { C_ACCENT }),
                )),
                Cell::from(Span::styled(
                    r.display_value(app.current_scan_type()),
                    Style::default()
                        .fg(if selected { C_GREEN } else { C_WHITE })
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    app.current_scan_type().label(),
                    Style::default().fg(C_DIM),
                )),
                Cell::from(Span::styled(
                    if r.region_name.is_empty() {
                        "[anon]"
                    } else {
                        &r.region_name
                    },
                    Style::default().fg(C_DIM),
                )),
            ])
            .style(Style::default().bg(bg))
            .height(1)
        })
        .collect();

    let title = format!(
        "Results  {}/{}  [Ctrl+W] Write  [Ctrl+R] Refresh  [Enter] Pin",
        app.results_selected + 1,
        app.scan_results.len()
    );
    f.render_widget(
        Table::new(
            rows,
            [
                Constraint::Length(20),
                Constraint::Length(16),
                Constraint::Length(6),
                Constraint::Min(10),
            ],
        )
        .header(header)
        .block(base_block(&title, app.input_mode == InputMode::None)),
        list_area,
    );
}
