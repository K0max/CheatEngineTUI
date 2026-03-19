//! Regions tab scroll behavior.

use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};

impl App {
    /// Handles keys while Regions tab is active.
    pub(super) fn handle_regions(&mut self, key: KeyEvent) {
        let n = self.regions.len();
        match key.code {
            KeyCode::Up => {
                if self.regions_scroll > 0 {
                    self.regions_scroll -= 1;
                }
            }
            KeyCode::Down => {
                if self.regions_scroll + 1 < n {
                    self.regions_scroll += 1;
                }
            }
            _ => {}
        }
    }
}
