//! Memory regions table rendering.

use crate::app::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::Span,
    widgets::{Cell, Paragraph, Row, Table},
};

use super::{C_ACCENT, C_BG, C_DIM, C_GREEN, C_RED, base_block};

pub(super) fn draw_regions(f: &mut Frame, app: &App, area: Rect) {
    let [inner] = Layout::default()
        .margin(1)
        .constraints([Constraint::Min(0)])
        .areas(area);

    if app.regions.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled("No process attached.", Style::default().fg(C_DIM)))
                .block(base_block("Memory Map", false)),
            inner,
        );
        return;
    }

    let visible = inner.height.saturating_sub(4) as usize;
    let start = app.regions_scroll;
    let end = (start + visible).min(app.regions.len());

    let header = Row::new(vec![
        Cell::from(Span::styled(
            "Start",
            Style::default().fg(C_ACCENT).add_modifier(ratatui::style::Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "End",
            Style::default().fg(C_ACCENT).add_modifier(ratatui::style::Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Perms",
            Style::default().fg(C_ACCENT).add_modifier(ratatui::style::Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Size",
            Style::default().fg(C_ACCENT).add_modifier(ratatui::style::Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Name",
            Style::default().fg(C_ACCENT).add_modifier(ratatui::style::Modifier::BOLD),
        )),
    ])
    .style(Style::default().bg(C_BG))
    .height(1);

    let rows: Vec<Row> = app.regions[start..end]
        .iter()
        .map(|r| {
            let perm_color = if r.is_writable() {
                C_RED
            } else if r.is_readable() {
                C_GREEN
            } else {
                C_DIM
            };
            let size_kb = r.size() / 1024;
            let size_str = if size_kb >= 1024 {
                format!("{:.1} MB", size_kb as f64 / 1024.0)
            } else {
                format!("{size_kb} KB")
            };
            Row::new(vec![
                Cell::from(format!("0x{:x}", r.start)),
                Cell::from(format!("0x{:x}", r.end)),
                Cell::from(Span::styled(&r.perms, Style::default().fg(perm_color))),
                Cell::from(size_str),
                Cell::from(Span::styled(
                    if r.name.is_empty() {
                        "[anonymous]"
                    } else {
                        &r.name
                    },
                    Style::default().fg(C_DIM),
                )),
            ])
            .height(1)
        })
        .collect();

    f.render_widget(
        Table::new(
            rows,
            [
                Constraint::Length(18),
                Constraint::Length(18),
                Constraint::Length(7),
                Constraint::Length(9),
                Constraint::Min(10),
            ],
        )
        .header(header)
        .block(base_block(
            &format!("Memory Map  {}/{} regions", start + 1, app.regions.len()),
            true,
        )),
        inner,
    );
}
