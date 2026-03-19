//! Application state machine
//!
//! Responsibilities are split by feature: picker, scan, results, pinned, regions,
//! and tab navigation.

mod fuzzy;
mod models;
mod navigation;
mod picker;
mod pinned;
mod regions;
mod results;
mod scan;

pub use models::{App, InputMode, PinnedEntry, Screen, Tab};

use crate::memory::ScanType;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn ctrl(key: &KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL)
}

impl App {
    /// Builds initial application state and loads the process list.
    pub fn new() -> Self {
        let mut app = App {
            screen: Screen::ProcessPicker,
            processes: Vec::new(),
            picker_selected: 0,
            picker_scroll: 0,
            picker_filter: String::new(),
            picker_filtered: Vec::new(),
            picker_list_height: 20,
            pid: None,
            pid_name: String::new(),
            regions: Vec::new(),
            tab: Tab::Scan,
            scan_type_index: 0,
            scan_results: Vec::new(),
            scan_count: 0,
            results_scroll: 0,
            results_selected: 0,
            pinned: Vec::new(),
            pinned_selected: 0,
            pinned_scroll: 0,
            regions_scroll: 0,
            input_mode: InputMode::None,
            input_buf: String::new(),
            status: "Select a process to attach.".to_string(),
            should_quit: false,
        };
        app.reload_processes();
        app
    }

    pub fn current_scan_type(&self) -> &ScanType {
        &ScanType::all()[self.scan_type_index]
    }

    /// Top-level key dispatcher based on the active screen.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if ctrl(&key) && matches!(key.code, KeyCode::Char('q') | KeyCode::Char('c')) {
            self.should_quit = true;
            return;
        }
        match self.screen {
            Screen::ProcessPicker => self.handle_picker(key),
            Screen::Main => self.handle_main(key),
        }
    }
}
