//! Memory subsystem facade.
//!
//! This module exposes a platform-neutral API for process enumeration,
//! memory region discovery, raw memory I/O, and typed value scanning.

mod types;
mod scan;

#[cfg(windows)]
mod platform_windows;
#[cfg(unix)]
mod platform_unix;

#[cfg(windows)]
use platform_windows as platform;
#[cfg(unix)]
use platform_unix as platform;

pub use platform::{get_memory_regions, list_processes, read_bytes, write_bytes};
pub use scan::{first_scan, next_scan, refresh_results};
pub use types::{
    ProcessInfo, MemoryRegion, ScanResult, ScanType, format_value, parse_value,
};
