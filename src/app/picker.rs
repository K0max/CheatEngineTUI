//! Process picker state updates and attach flow.

use crate::app::{ctrl, App, InputMode, Screen, Tab};
use crate::memory::{self, list_processes, ProcessInfo};
use crossterm::event::{KeyCode, KeyEvent};

use super::fuzzy::fuzzy_match;

impl App {
    /// Refreshes processes from the OS and reapplies the active filter.
    pub fn reload_processes(&mut self) {
        match list_processes() {
            Ok(procs) => {
                self.processes = procs;
                self.apply_picker_filter();
                self.status = format!("Found {} processes. Type to filter.", self.processes.len());
            }
            Err(e) => {
                self.status = format!("Could not list processes: {e}");
            }
        }
    }

    /// Applies fuzzy name matching (and PID contains fallback) to process list.
    pub fn apply_picker_filter(&mut self) {
        let filter = self.picker_filter.to_lowercase();
        if filter.is_empty() {
            self.picker_filtered = self
                .processes
                .iter()
                .enumerate()
                .map(|(i, _)| (i, vec![]))
                .collect();
        } else {
            let mut scored: Vec<(i64, usize, Vec<usize>)> = self
                .processes
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let name_lc = p.name.to_lowercase();
                    if let Some((score, positions)) = fuzzy_match(&name_lc, &filter) {
                        Some((score, i, positions))
                    } else if p.pid.to_string().contains(&filter) {
                        Some((i64::MIN, i, vec![]))
                    } else {
                        None
                    }
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0));
            self.picker_filtered = scored.into_iter().map(|(_, i, pos)| (i, pos)).collect();
        }

        if self.picker_selected >= self.picker_filtered.len() {
            self.picker_selected = self.picker_filtered.len().saturating_sub(1);
        }
        self.picker_scroll = 0;
    }

    pub fn picker_current(&self) -> Option<&ProcessInfo> {
        let (idx, _) = self.picker_filtered.get(self.picker_selected)?;
        self.processes.get(*idx)
    }

    /// Returns highlighted character positions for the filtered row.
    pub fn picker_match_positions(&self, filtered_idx: usize) -> &[usize] {
        self.picker_filtered
            .get(filtered_idx)
            .map(|(_, pos)| pos.as_slice())
            .unwrap_or(&[])
    }

    /// Handles keyboard interactions in process picker mode.
    pub(super) fn handle_picker(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                self.try_attach_selected();
            }
            KeyCode::Esc => {
                self.picker_filter.clear();
                self.apply_picker_filter();
                self.status = "Filter cleared.".to_string();
            }
            KeyCode::Char('r') if ctrl(&key) => {
                self.reload_processes();
            }
            KeyCode::Up => {
                if self.picker_selected > 0 {
                    self.picker_selected -= 1;
                    self.clamp_picker_scroll();
                }
            }
            KeyCode::Down => {
                if self.picker_selected + 1 < self.picker_filtered.len() {
                    self.picker_selected += 1;
                    self.clamp_picker_scroll();
                }
            }
            KeyCode::Backspace => {
                self.picker_filter.pop();
                self.apply_picker_filter();
            }
            KeyCode::Char(c) if !ctrl(&key) => {
                self.picker_filter.push(c);
                self.apply_picker_filter();
            }
            _ => {}
        }
    }

    fn clamp_picker_scroll(&mut self) {
        // Keep selected row inside the current viewport.
        let visible = self.picker_list_height.max(1);
        if self.picker_selected < self.picker_scroll {
            self.picker_scroll = self.picker_selected;
        } else if self.picker_selected >= self.picker_scroll + visible {
            self.picker_scroll = self.picker_selected + 1 - visible;
        }
    }

    fn try_attach_selected(&mut self) {
        // Resolve selected process first so we can safely mutate app state.
        let Some(proc) = self.picker_current() else {
            self.status = "No process selected.".to_string();
            return;
        };
        let pid = proc.pid;
        let name = proc.name.clone();

        match memory::get_memory_regions(pid) {
            Ok(regions) => {
                self.pid = Some(pid);
                self.pid_name = name.clone();
                self.regions = regions;
                self.scan_results.clear();
                self.scan_count = 0;
                self.results_selected = 0;
                self.results_scroll = 0;
                self.tab = Tab::Scan;
                self.input_mode = InputMode::ScanValue;
                self.input_buf.clear();
                self.screen = Screen::Main;
                self.status = format!(
                    "Attached to '{}' (PID {}). {} regions.",
                    name,
                    pid,
                    self.regions.len()
                );
            }
            Err(e) => {
                self.status = format!("Attach failed: {e}");
            }
        }
    }
}
