//! Pinned addresses tab interactions.

use crate::app::{ctrl, App, InputMode};
use crate::memory;
use crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// Handles keys while Pinned tab is active.
    pub(super) fn handle_pinned(&mut self, key: KeyEvent) {
        let n = self.pinned.len();

        match self.input_mode {
            InputMode::PinnedWrite => match key.code {
                KeyCode::Enter => self.do_write_pinned(),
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
            InputMode::PinnedRename => match key.code {
                KeyCode::Enter => {
                    if let Some(p) = self.pinned.get_mut(self.pinned_selected) {
                        if !self.input_buf.is_empty() {
                            p.label = self.input_buf.clone();
                        }
                    }
                    self.input_mode = InputMode::None;
                    self.input_buf.clear();
                    self.status = "Label updated.".to_string();
                }
                KeyCode::Esc => {
                    self.input_mode = InputMode::None;
                    self.input_buf.clear();
                    self.status = "Rename cancelled.".to_string();
                }
                KeyCode::Backspace => {
                    self.input_buf.pop();
                }
                KeyCode::Char(c) if !ctrl(&key) => {
                    self.input_buf.push(c);
                }
                _ => {}
            },
            InputMode::None => {
                if n == 0 {
                    return;
                }
                match key.code {
                    KeyCode::Up => {
                        if self.pinned_selected > 0 {
                            self.pinned_selected -= 1;
                        }
                        self.clamp_pinned_scroll();
                    }
                    KeyCode::Down => {
                        if self.pinned_selected + 1 < n {
                            self.pinned_selected += 1;
                        }
                        self.clamp_pinned_scroll();
                    }
                    KeyCode::Char('w') if ctrl(&key) => {
                        if let Some(p) = self.pinned.get(self.pinned_selected) {
                            self.status = format!("Write to '{}' (current: {})", p.label, p.display_value());
                            self.input_mode = InputMode::PinnedWrite;
                            self.input_buf.clear();
                        }
                    }
                    KeyCode::Char('r') if ctrl(&key) => {
                        self.refresh_pinned();
                    }
                    KeyCode::Char('n') if ctrl(&key) => {
                        if let Some(p) = self.pinned.get(self.pinned_selected) {
                            self.input_buf = p.label.clone();
                            self.input_mode = InputMode::PinnedRename;
                            self.status = format!("Rename '{}' — press Enter to confirm", p.label);
                        }
                    }
                    KeyCode::Delete => {
                        self.unpin_selected();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Writes user-provided value bytes into the selected pinned address.
    fn do_write_pinned(&mut self) {
        let pid = match self.pid {
            Some(p) => p,
            None => return,
        };
        let Some(entry) = self.pinned.get(self.pinned_selected) else {
            return;
        };
        let addr = entry.addr;
        let scan_type = entry.scan_type.clone();

        match memory::parse_value(&self.input_buf, &scan_type) {
            Ok(bytes) => match memory::write_bytes(pid, addr, &bytes) {
                Ok(()) => {
                    self.status = format!(
                        "Wrote {} to '{}'.",
                        self.input_buf,
                        self.pinned[self.pinned_selected].label
                    );
                    self.pinned[self.pinned_selected].value_bytes = bytes.clone();
                    if let Some(r) = self.scan_results.iter_mut().find(|r| r.addr == addr) {
                        r.value_bytes = bytes;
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

    /// Re-reads each pinned value from process memory for live updates.
    fn refresh_pinned(&mut self) {
        let pid = match self.pid {
            Some(p) => p,
            None => return,
        };
        for entry in &mut self.pinned {
            let sz = entry.scan_type.byte_size();
            if let Ok(bytes) = memory::read_bytes(pid, entry.addr, sz) {
                entry.value_bytes = bytes;
            }
        }
        self.status = "Pinned values refreshed.".to_string();
    }

    /// Removes the selected pinned entry and keeps selection valid.
    fn unpin_selected(&mut self) {
        if self.pinned.is_empty() {
            return;
        }
        let label = self.pinned[self.pinned_selected].label.clone();
        self.pinned.remove(self.pinned_selected);
        if self.pinned_selected > 0 && self.pinned_selected >= self.pinned.len() {
            self.pinned_selected -= 1;
        }
        self.status = format!("Unpinned '{}'.", label);
    }

    fn clamp_pinned_scroll(&mut self) {
        // Pinned table currently shows up to 20 visible data rows.
        let visible = 20usize;
        if self.pinned_selected < self.pinned_scroll {
            self.pinned_scroll = self.pinned_selected;
        } else if self.pinned_selected >= self.pinned_scroll + visible {
            self.pinned_scroll = self.pinned_selected + 1 - visible;
        }
    }
}
