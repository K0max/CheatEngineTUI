//! Process picker view rendering.

use crate::app::App;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};

use super::{C_ACCENT, C_BG, C_BORDER, C_DIM, C_HIGHLIGHT, C_PANEL, C_WHITE, C_YELLOW, base_block, key_span};

pub(super) fn draw_picker(f: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .margin(1)
        .split(area);

    let title = Paragraph::new(Span::styled(
        "⚙  CHEAT ENGINE — Select a Process",
        Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
    ))
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(C_BORDER))
            .style(Style::default().bg(C_PANEL)),
    );
    f.render_widget(title, chunks[0]);

    let search_text = format!("  🔍 {}█", app.picker_filter);
    let filter_title = format!(
        "Filter  ({} / {} processes)",
        app.picker_filtered.len(),
        app.processes.len()
    );
    let search = Paragraph::new(Span::styled(&search_text, Style::default().fg(C_WHITE)))
        .block(base_block(&filter_title, true));
    f.render_widget(search, chunks[1]);

    let list_area = chunks[2];
    // Borders + header consume 3 rows.
    let inner_height = list_area.height.saturating_sub(3) as usize;

    let header = Row::new(vec![
        Cell::from(Span::styled(
            "PID",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
        Cell::from(Span::styled(
            "Name",
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        )),
    ])
    .style(Style::default().bg(C_BG))
    .height(1);

    // Feed measured viewport height back into app scroll logic.
    app.picker_list_height = inner_height;

    let start = app.picker_scroll;
    let end = (start + inner_height).min(app.picker_filtered.len());

    let rows: Vec<Row> = app.picker_filtered[start..end]
        .iter()
        .enumerate()
        .map(|(rel, (proc_idx, _))| {
            let abs = start + rel;
            let proc = &app.processes[*proc_idx];
            let selected = abs == app.picker_selected;
            let bg = if selected { C_HIGHLIGHT } else { C_PANEL };

            let pid_style = Style::default()
                .fg(if selected { C_YELLOW } else { C_DIM })
                .bg(bg)
                .add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                });

            let positions = app.picker_match_positions(abs);
            let name_cell = if positions.is_empty() {
                let fg = if selected { C_WHITE } else { Color::Reset };
                Cell::from(Span::styled(
                    proc.name.clone(),
                    Style::default().fg(fg).bg(bg).add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
                ))
            } else {
                let mut spans: Vec<Span> = Vec::new();
                let pos_set: std::collections::HashSet<usize> = positions.iter().copied().collect();
                for (i, ch) in proc.name.chars().enumerate() {
                    let style = if pos_set.contains(&i) {
                        Style::default()
                            .fg(C_ACCENT)
                            .bg(bg)
                            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                    } else {
                        Style::default().fg(if selected { C_WHITE } else { C_DIM }).bg(bg)
                    };
                    spans.push(Span::styled(ch.to_string(), style));
                }
                Cell::from(Line::from(spans))
            };

            Row::new(vec![
                Cell::from(Span::styled(proc.pid.to_string(), pid_style)),
                name_cell,
            ])
            .style(Style::default().bg(bg))
            .height(1)
        })
        .collect();

    let scroll_info = if app.picker_filtered.len() > inner_height {
        format!(
            "Process List  ↑↓  [{}/{}]",
            app.picker_selected + 1,
            app.picker_filtered.len()
        )
    } else {
        "Process List".to_string()
    };

    let table = Table::new(rows, [Constraint::Length(8), Constraint::Min(20)])
        .header(header)
        .block(base_block(&scroll_info, false));
    f.render_widget(table, list_area);

    let help = Paragraph::new(Line::from(vec![
        key_span("↑/↓"),
        Span::raw(" Navigate  "),
        key_span("Enter"),
        Span::raw(" Attach  "),
        key_span("Type"),
        Span::raw(" Filter  "),
        key_span("Esc"),
        Span::raw(" Clear filter  "),
        key_span("Ctrl+R"),
        Span::raw(" Refresh list  "),
        key_span("Ctrl+Q"),
        Span::raw(" Quit"),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(C_BORDER))
            .style(Style::default().bg(C_PANEL)),
    );
    f.render_widget(help, chunks[3]);
}
