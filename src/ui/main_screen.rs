//! Rendering for the post-attach main screen (tabs + content + status).

use crate::app::{App, Tab};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
};

use super::{
    C_ACCENT, C_BG, C_BORDER, C_DIM, C_GREEN, C_PANEL, C_RED, C_WHITE, C_YELLOW, key_span,
    pinned::draw_pinned, regions::draw_regions, results::draw_results, scan::draw_scan,
};

pub(super) fn draw_main(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(7)])
        .split(area);

    draw_tabs(f, app, chunks[0]);
    match app.tab {
        Tab::Scan => draw_scan(f, app, chunks[1]),
        Tab::Results => draw_results(f, app, chunks[1]),
        Tab::Pinned => draw_pinned(f, app, chunks[1]),
        Tab::Regions => draw_regions(f, app, chunks[1]),
    }
    draw_status(f, app, chunks[2]);
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let attached = format!(
        "  ⚙ CHEAT ENGINE  │  {} (PID {}) ",
        app.pid_name,
        app.pid.unwrap_or(0)
    );

    let titles: Vec<Line> = vec![
        Line::from(vec![key_span("1"), Span::raw(" Scan ")]),
        Line::from(vec![key_span("2"), Span::raw(" Results ")]),
        Line::from(vec![
            key_span("3"),
            Span::raw(" Pinned "),
            Span::styled(
                format!("({}) ", app.pinned.len()),
                Style::default().fg(if app.pinned.is_empty() { C_DIM } else { C_GREEN }),
            ),
        ]),
        Line::from(vec![key_span("4"), Span::raw(" Regions ")]),
    ];

    let tabs = Tabs::new(titles)
        .select(app.tab.index())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(C_BORDER))
                .title(Span::styled(
                    &attached,
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
                ))
                .style(Style::default().bg(C_PANEL)),
        )
        .highlight_style(
            Style::default()
                .fg(C_BG)
                .bg(C_ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled(" │ ", Style::default().fg(C_BORDER)));

    f.render_widget(tabs, area);
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    // Use color cues so important failures/successes stand out quickly.
    let status_color = if app.status.to_lowercase().contains("fail")
        || app.status.to_lowercase().contains("error")
    {
        C_RED
    } else if app.status.contains("complete")
        || app.status.contains("Attached")
        || app.status.contains("Wrote")
    {
        C_GREEN
    } else {
        C_WHITE
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(4)])
        .split(area);

    f.render_widget(
        Paragraph::new(Span::styled(&app.status, Style::default().fg(status_color))).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(C_BORDER))
                .title(Span::styled(" Notifications ", Style::default().fg(C_DIM)))
                .style(Style::default().bg(C_PANEL)),
        ),
        chunks[0],
    );

    let kv = |k: &'static str, v: &'static str| -> Vec<Span<'static>> {
        vec![
            Span::styled(
                format!("[{k}]"),
                Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {v}   "), Style::default().fg(C_DIM)),
        ]
    };

    let lines: Vec<Line> = match app.tab {
        Tab::Scan => vec![
            Line::from(
                [
                    kv("Enter", "Scan"),
                    kv("←/→", "Change type"),
                    kv("Ctrl+R", "Reset scan"),
                    kv("Esc", "Clear input"),
                ]
                .concat(),
            ),
            Line::from(
                [
                    kv("Tab", "Next panel"),
                    kv("Shift+Tab", "Previous panel"),
                    kv("Ctrl+P", "Pick process"),
                    kv("Ctrl+Q", "Quit"),
                ]
                .concat(),
            ),
        ],
        Tab::Results => vec![
            Line::from(
                [
                    kv("↑/↓", "Select"),
                    kv("Ctrl+W", "Write value"),
                    kv("Ctrl+R", "Refresh"),
                    kv("Enter", "Pin address"),
                    kv("Esc", "Cancel write"),
                ]
                .concat(),
            ),
            Line::from(
                [
                    kv("Tab", "Next panel"),
                    kv("Shift+Tab", "Previous panel"),
                    kv("Ctrl+P", "Pick process"),
                    kv("Ctrl+Q", "Quit"),
                ]
                .concat(),
            ),
        ],
        Tab::Pinned => vec![
            Line::from(
                [
                    kv("↑/↓", "Select"),
                    kv("Ctrl+W", "Write value"),
                    kv("Ctrl+R", "Refresh"),
                    kv("Ctrl+N", "Rename label"),
                    kv("Del", "Unpin"),
                    kv("Esc", "Cancel"),
                ]
                .concat(),
            ),
            Line::from(
                [
                    kv("Tab", "Next panel"),
                    kv("Shift+Tab", "Previous panel"),
                    kv("Ctrl+P", "Pick process"),
                    kv("Ctrl+Q", "Quit"),
                ]
                .concat(),
            ),
        ],
        Tab::Regions => vec![
            Line::from([kv("↑/↓", "Scroll")].concat()),
            Line::from(
                [
                    kv("Tab", "Next panel"),
                    kv("Shift+Tab", "Previous panel"),
                    kv("Ctrl+P", "Pick process"),
                    kv("Ctrl+Q", "Quit"),
                ]
                .concat(),
            ),
        ],
    };

    f.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(C_BORDER))
                .title(Span::styled(" Shortcuts ", Style::default().fg(C_DIM)))
                .style(Style::default().bg(C_PANEL)),
        ),
        chunks[1],
    );
}
