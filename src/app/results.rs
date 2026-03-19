//! Results tab interactions: selection, refresh, write, and pinning.

use crate::app::{ctrl, App, InputMode, PinnedEntry};
use crate::memory::{self, refresh_results};
use crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// Handles keys while Results tab is active.
    pub(super) fn handle_results(&mut self, key: KeyEvent) {
        let n = self.scan_results.len();
        if n == 0 {
            return;
        }

        match self.input_mode {
            InputMode::WriteValue => match key.code {
                KeyCode::Enter => self.do_write_result(),
                KeyCode::Esc => {
                    self.input_mode = InputMode::None;
                    self.input_buf.clear();
                    self.status = "Write cancelled.".to_string();
                }
                KeyCode::Backspace => {
                    self.input_buf.pop();
                }
                KeyCode::Char(c) if !ctrl(&key) && (c.is_ascii_digit() || c == '-' || c == '.') => {
                    self.input_buf.push(c);
                }
                _ => {}
            },
            InputMode::None => match key.code {
                KeyCode::Up => {
                    if self.results_selected > 0 {
                        self.results_selected -= 1;
                    }
                    self.clamp_results_scroll();
                }
                KeyCode::Down => {
                    if self.results_selected + 1 < n {
                        self.results_selected += 1;
                    }
                    self.clamp_results_scroll();
                }
                KeyCode::Char('w') if ctrl(&key) => {
                    self.input_mode = InputMode::WriteValue;
                    self.input_buf.clear();
                    if let Some(r) = self.scan_results.get(self.results_selected) {
                        self.status = format!(
                            "Write to 0x{:x}  (current: {})",
                            r.addr,
                            r.display_value(self.current_scan_type())
                        );
                    }
                }
                KeyCode::Char('r') if ctrl(&key) => {
                    if let Some(pid) = self.pid {
                        let scan_type = self.current_scan_type().clone();
                        refresh_results(pid, &scan_type, &mut self.scan_results);
                        self.status = "Results refreshed.".to_string();
                    }
                }
                KeyCode::Enter => {
                    self.pin_selected_result();
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn pin_selected_result(&mut self) {
        let scan_type = self.current_scan_type().clone();
        let Some(r) = self.scan_results.get(self.results_selected) else {
            return;
        };

        // Avoid duplicate pinned rows for the same address.
        if self.pinned.iter().any(|p| p.addr == r.addr) {
            self.status = format!("0x{:x} is already pinned.", r.addr);
            return;
        }

        let label = if r.region_name.is_empty() {
            format!("0x{:x}", r.addr)
        } else {
            format!("{} @ 0x{:x}", r.region_name, r.addr)
        };

        self.pinned.push(PinnedEntry {
            addr: r.addr,
            label,
            scan_type,
            value_bytes: r.value_bytes.clone(),
        });
        self.status = format!("Pinned 0x{:x}. {} pinned total.", r.addr, self.pinned.len());
    }

    /// Parses user input and writes it to the currently selected result address.
    fn do_write_result(&mut self) {
        let pid = match self.pid {
            Some(p) => p,
            None => return,
        };
        let addr = match self.scan_results.get(self.results_selected) {
            Some(r) => r.addr,
            None => return,
        };

        match memory::parse_value(&self.input_buf, self.current_scan_type()) {
            Ok(bytes) => match memory::write_bytes(pid, addr, &bytes) {
                Ok(()) => {
                    self.status = format!("Wrote {} to 0x{:x}.", self.input_buf, addr);
                    if let Some(r) = self.scan_results.get_mut(self.results_selected) {
                        r.value_bytes = bytes.clone();
                    }
                    if let Some(p) = self.pinned.iter_mut().find(|p| p.addr == addr) {
                        p.value_bytes = bytes;
                    }
                }
                Err(e) => {
                    self.status = format!("Write failed: {e}");
                }
            },
            Err(e) => {
                self.status = format!("Parse error: {e}");
            }
        }

        self.input_mode = InputMode::None;
        self.input_buf.clear();
    }

    fn clamp_results_scroll(&mut self) {
        // Results table currently shows up to 20 visible data rows.
        let visible = 20usize;
        if self.results_selected < self.results_scroll {
            self.results_scroll = self.results_selected;
        } else if self.results_selected >= self.results_scroll + visible {
            self.results_scroll = self.results_selected + 1 - visible;
        }
    }
}
