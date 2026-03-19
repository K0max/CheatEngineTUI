//! Scan tab rendering.

use crate::app::{App, InputMode};
use crate::memory::ScanType;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{C_ACCENT, C_BG, C_DIM, C_GREEN, C_WHITE, base_block};

pub(super) fn draw_scan(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Length(5), Constraint::Min(0)])
        .margin(2)
        .split(area);

    let prompt = if app.scan_count == 0 {
        format!("  Value › {}█", app.input_buf)
    } else {
        format!("  Narrow scan #{} › {}█", app.scan_count + 1, app.input_buf)
    };
    f.render_widget(
        Paragraph::new(Span::styled(prompt, Style::default().fg(C_WHITE))).block(base_block(
            if app.scan_count == 0 {
                "First Scan  [Enter] search"
            } else {
                "Narrowing Scan  [Enter] filter · [Ctrl+R] reset · [Esc] clear"
            },
            app.input_mode == InputMode::ScanValue,
        )),
        chunks[0],
    );

    let types: Vec<Span> = ScanType::all()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i == app.scan_type_index {
                Span::styled(
                    format!(" ▶ {} ◀ ", t.label()),
                    Style::default()
                        .fg(C_BG)
                        .bg(C_ACCENT)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(format!("   {}   ", t.label()), Style::default().fg(C_DIM))
            }
        })
        .collect();
    f.render_widget(
        Paragraph::new(Line::from(types)).block(base_block("Data Type  [←/→] to change", false)),
        chunks[1],
    );

    let stats = vec![
        Line::from(vec![
            Span::styled("Scans : ", Style::default().fg(C_DIM)),
            Span::styled(
                app.scan_count.to_string(),
                Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Hits  : ", Style::default().fg(C_DIM)),
            Span::styled(
                app.scan_results.len().to_string(),
                Style::default()
                    .fg(if app.scan_results.is_empty() { C_DIM } else { C_GREEN })
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];
    f.render_widget(Paragraph::new(stats).block(base_block("Statistics", false)), chunks[2]);
}
