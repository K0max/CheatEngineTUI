//! Cross-tab navigation and main-screen key routing.

use crate::app::{ctrl, App, InputMode, Screen, Tab};
use crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// Handles keys while the app is on the main screen.
    pub(super) fn handle_main(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Tab => {
                self.tab = self.tab.next();
                self.on_tab_enter();
                return;
            }
            KeyCode::BackTab => {
                self.tab = self.tab.prev();
                self.on_tab_enter();
                return;
            }
            _ => {}
        }

        if ctrl(&key) && key.code == KeyCode::Char('p') {
            self.screen = Screen::ProcessPicker;
            self.reload_processes();
            return;
        }

        match self.tab {
            Tab::Scan => self.handle_scan(key),
            Tab::Results => self.handle_results(key),
            Tab::Pinned => self.handle_pinned(key),
            Tab::Regions => self.handle_regions(key),
        }
    }

    fn on_tab_enter(&mut self) {
        // Cancel transient edit modes when switching tabs.
        if self.input_mode == InputMode::WriteValue
            || self.input_mode == InputMode::PinnedWrite
            || self.input_mode == InputMode::PinnedRename
        {
            self.input_mode = InputMode::None;
            self.input_buf.clear();
        }

        self.input_mode = match self.tab {
            Tab::Scan => InputMode::ScanValue,
            _ => InputMode::None,
        };
    }
}
