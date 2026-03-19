//! Shared types and helpers for memory scanning

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub start: u64,
    pub end: u64,
    pub perms: String,
    pub name: String,
}

impl MemoryRegion {
    /// Raw region length in bytes.
    pub fn size(&self) -> u64 { self.end - self.start }
    /// True if the region can be read according to parsed permissions.
    pub fn is_readable(&self) -> bool { self.perms.contains('R') || self.perms.contains('r') }
    /// True if the region can be written according to parsed permissions.
    pub fn is_writable(&self) -> bool { self.perms.contains('W') || self.perms.contains('w') }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScanType { I32, I64, U32, U64, F32, F64 }

impl ScanType {
    /// Byte width for this scalar type.
    pub fn byte_size(&self) -> usize {
        match self { ScanType::I32 | ScanType::U32 | ScanType::F32 => 4, _ => 8 }
    }
    /// Short human-readable label used in UI tables and controls.
    pub fn label(&self) -> &'static str {
        match self {
            ScanType::I32 => "i32", ScanType::I64 => "i64",
            ScanType::U32 => "u32", ScanType::U64 => "u64",
            ScanType::F32 => "f32", ScanType::F64 => "f64",
        }
    }
    /// Stable ordering used by type cycling controls.
    pub fn all() -> &'static [ScanType] {
        use ScanType::*; &[I32, I64, U32, U64, F32, F64]
    }
}

/// Parses user input into native-endian bytes for the selected scan type.
pub fn parse_value(s: &str, scan_type: &ScanType) -> anyhow::Result<Vec<u8>> {
    use anyhow::Context;
    let s = s.trim();
    Ok(match scan_type {
        ScanType::I32 => s.parse::<i32>().context("Expected i32")?.to_ne_bytes().to_vec(),
        ScanType::I64 => s.parse::<i64>().context("Expected i64")?.to_ne_bytes().to_vec(),
        ScanType::U32 => s.parse::<u32>().context("Expected u32")?.to_ne_bytes().to_vec(),
        ScanType::U64 => s.parse::<u64>().context("Expected u64")?.to_ne_bytes().to_vec(),
        ScanType::F32 => s.parse::<f32>().context("Expected f32")?.to_ne_bytes().to_vec(),
        ScanType::F64 => s.parse::<f64>().context("Expected f64")?.to_ne_bytes().to_vec(),
    })
}

/// Converts raw bytes into display text for the selected scan type.
pub fn format_value(bytes: &[u8], scan_type: &ScanType) -> String {
    if bytes.len() < scan_type.byte_size() { return "??".to_string(); }
    match scan_type {
        ScanType::I32 => i32::from_ne_bytes(bytes[..4].try_into().unwrap()).to_string(),
        ScanType::I64 => i64::from_ne_bytes(bytes[..8].try_into().unwrap()).to_string(),
        ScanType::U32 => u32::from_ne_bytes(bytes[..4].try_into().unwrap()).to_string(),
        ScanType::U64 => u64::from_ne_bytes(bytes[..8].try_into().unwrap()).to_string(),
        ScanType::F32 => format!("{:.4}", f32::from_ne_bytes(bytes[..4].try_into().unwrap())),
        ScanType::F64 => format!("{:.4}", f64::from_ne_bytes(bytes[..8].try_into().unwrap())),
    }
}

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub addr: u64,
    pub value_bytes: Vec<u8>,
    pub region_name: String,
}

impl ScanResult {
    /// Convenience formatter for rendering a typed value in UI tables.
    pub fn display_value(&self, scan_type: &ScanType) -> String {
        format_value(&self.value_bytes, scan_type)
    }
}
