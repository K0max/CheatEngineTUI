//! Core application data model.
//!
//! This file defines persistent UI state and enums shared by handlers/renderers.

use crate::memory::{MemoryRegion, ProcessInfo, ScanResult, ScanType};

#[derive(Debug, Clone)]
pub struct PinnedEntry {
    pub addr: u64,
    /// User-visible label that can be renamed from the pinned tab.
    pub label: String,
    /// Type used to decode and encode this address.
    pub scan_type: ScanType,
    /// Last sampled bytes for display and optimistic UI updates.
    pub value_bytes: Vec<u8>,
}

impl PinnedEntry {
    pub fn display_value(&self) -> String {
        crate::memory::format_value(&self.value_bytes, &self.scan_type)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    /// Process selection view.
    ProcessPicker,
    /// Main multi-tab view after attaching to a process.
    Main,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    Scan,
    Results,
    Pinned,
    Regions,
}

impl Tab {
    pub fn next(&self) -> Tab {
        match self {
            Tab::Scan => Tab::Results,
            Tab::Results => Tab::Pinned,
            Tab::Pinned => Tab::Regions,
            Tab::Regions => Tab::Scan,
        }
    }

    pub fn prev(&self) -> Tab {
        match self {
            Tab::Scan => Tab::Regions,
            Tab::Results => Tab::Scan,
            Tab::Pinned => Tab::Results,
            Tab::Regions => Tab::Pinned,
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Tab::Scan => 0,
            Tab::Results => 1,
            Tab::Pinned => 2,
            Tab::Regions => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    None,
    /// Numeric input used by the Scan tab.
    ScanValue,
    /// Value input for writing a selected scan result.
    WriteValue,
    /// Value input for writing a selected pinned entry.
    PinnedWrite,
    /// Free-text input for renaming a pinned entry label.
    PinnedRename,
}

pub struct App {
    pub screen: Screen,

    pub processes: Vec<ProcessInfo>,
    pub picker_selected: usize,
    pub picker_scroll: usize,
    pub picker_filter: String,
    pub picker_filtered: Vec<(usize, Vec<usize>)>,
    pub picker_list_height: usize,

    pub pid: Option<u32>,
    pub pid_name: String,
    pub regions: Vec<MemoryRegion>,

    pub tab: Tab,

    pub scan_type_index: usize,
    pub scan_results: Vec<ScanResult>,
    pub scan_count: usize,

    pub results_scroll: usize,
    pub results_selected: usize,

    pub pinned: Vec<PinnedEntry>,
    pub pinned_selected: usize,
    pub pinned_scroll: usize,

    pub regions_scroll: usize,

    pub input_mode: InputMode,
    pub input_buf: String,

    pub status: String,
    pub should_quit: bool,
}
