//! Scan tab input handling and scan execution.

use crate::app::{ctrl, App, InputMode, Tab};
use crate::memory::{self, first_scan, next_scan, ScanType};
use crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// Handles keys while Scan tab is active.
    pub(super) fn handle_scan(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => self.do_scan(),
            KeyCode::Esc => {
                self.input_buf.clear();
                self.status = "Input cleared.".to_string();
            }
            KeyCode::Char('r') if ctrl(&key) => {
                self.do_reset_scan();
            }
            KeyCode::Left => {
                let len = ScanType::all().len();
                self.scan_type_index = (self.scan_type_index + len - 1) % len;
            }
            KeyCode::Right => {
                self.scan_type_index = (self.scan_type_index + 1) % ScanType::all().len();
            }
            KeyCode::Backspace => {
                self.input_buf.pop();
            }
            KeyCode::Char(c) if !ctrl(&key) && (c.is_ascii_digit() || c == '-' || c == '.') => {
                self.input_buf.push(c);
            }
            _ => {}
        }
    }

    fn do_reset_scan(&mut self) {
        self.scan_results.clear();
        self.scan_count = 0;
        self.input_buf.clear();
        self.status = "Scan reset.".to_string();
    }

    /// Runs first scan or narrowing scan depending on current scan_count.
    fn do_scan(&mut self) {
        let pid = match self.pid {
            Some(p) => p,
            None => {
                self.status = "Not attached.".to_string();
                return;
            }
        };
        let needle = match memory::parse_value(&self.input_buf, self.current_scan_type()) {
            Ok(v) => v,
            Err(e) => {
                self.status = format!("Parse error: {e}");
                return;
            }
        };

        if self.scan_count == 0 {
            match first_scan(pid, &needle, self.current_scan_type(), &self.regions) {
                Ok(results) => {
                    let n = results.len();
                    self.scan_results = results;
                    self.scan_count = 1;
                    self.results_selected = 0;
                    self.results_scroll = 0;
                    self.input_buf.clear();
                    self.status = format!("First scan complete. Found {n} matches.");
                    if n > 0 {
                        self.tab = Tab::Results;
                        self.input_mode = InputMode::None;
                    }
                }
                Err(e) => {
                    self.status = format!("Scan error: {e}");
                }
            }
        } else {
            match next_scan(pid, &needle, self.current_scan_type(), &self.scan_results) {
                Ok(results) => {
                    let n = results.len();
                    self.scan_results = results;
                    self.scan_count += 1;
                    self.results_selected = 0;
                    self.results_scroll = 0;
                    self.input_buf.clear();
                    self.status = format!("Scan #{}: {} matches remaining.", self.scan_count, n);
                    if n > 0 {
                        self.tab = Tab::Results;
                        self.input_mode = InputMode::None;
                    }
                }
                Err(e) => {
                    self.status = format!("Scan error: {e}");
                }
            }
        }
    }
}
