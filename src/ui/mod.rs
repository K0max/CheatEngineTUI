//! Ratatui rendering
//!
//! The UI is split by screen/tab to keep rendering code small and local.

mod main_screen;
mod picker;
mod pinned;
mod regions;
mod results;
mod scan;

use crate::app::{App, Screen};
use ratatui::{
    Frame,
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders},
};

pub(super) const C_BG: Color = Color::Rgb(18, 18, 28);
pub(super) const C_PANEL: Color = Color::Rgb(28, 28, 42);
pub(super) const C_BORDER: Color = Color::Rgb(80, 80, 130);
pub(super) const C_ACCENT: Color = Color::Rgb(100, 220, 255);
pub(super) const C_GREEN: Color = Color::Rgb(80, 220, 120);
pub(super) const C_RED: Color = Color::Rgb(255, 90, 90);
pub(super) const C_YELLOW: Color = Color::Rgb(255, 200, 60);
pub(super) const C_DIM: Color = Color::Rgb(100, 100, 140);
pub(super) const C_WHITE: Color = Color::Rgb(220, 220, 240);
pub(super) const C_SELECTED: Color = Color::Rgb(40, 50, 90);
pub(super) const C_HIGHLIGHT: Color = Color::Rgb(50, 70, 120);

pub(super) fn base_block(title: &str, active: bool) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if active { C_ACCENT } else { C_BORDER }))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
        ))
        .style(Style::default().bg(C_PANEL))
}

pub(super) fn key_span(label: &str) -> Span<'static> {
    Span::styled(
        format!("[{label}]"),
        Style::default().fg(C_YELLOW).add_modifier(Modifier::BOLD),
    )
}

/// Root renderer. Delegates to picker or main-screen renderer.
pub fn draw(f: &mut Frame, app: &mut App) {
    f.render_widget(Block::default().style(Style::default().bg(C_BG)), f.area());
    match app.screen {
        Screen::ProcessPicker => picker::draw_picker(f, app, f.area()),
        Screen::Main => main_screen::draw_main(f, app, f.area()),
    }
}
