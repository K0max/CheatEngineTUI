//! Unix (/proc) process and memory I/O backend.

use super::{MemoryRegion, ProcessInfo};
use anyhow::{Context, Result};
use std::{fs, io::{Read, Seek, SeekFrom, Write}};

/// Enumerates running processes by walking /proc and reading /proc/<pid>/comm.
pub fn list_processes() -> Result<Vec<ProcessInfo>> {
    let mut procs = Vec::new();
    for entry in fs::read_dir("/proc")? {
        let entry = entry?;
        let fname = entry.file_name();
        let Ok(pid) = fname.to_string_lossy().parse::<u32>() else { continue };
        let comm = fs::read_to_string(format!("/proc/{pid}/comm"))
            .unwrap_or_default().trim().to_string();
        let name = if comm.is_empty() { format!("<{pid}>") } else { comm };
        procs.push(ProcessInfo { pid, name });
    }
    procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(procs)
}

/// Parses /proc/<pid>/maps into coarse memory regions.
pub fn get_memory_regions(pid: u32) -> Result<Vec<MemoryRegion>> {
    let maps = fs::read_to_string(format!("/proc/{pid}/maps"))
        .with_context(|| format!("Cannot read /proc/{pid}/maps"))?;
    let mut regions = Vec::new();
    for line in maps.lines() {
        let parts: Vec<&str> = line.splitn(6, ' ').collect();
        if parts.len() < 2 { continue; }
        let range: Vec<&str> = parts[0].split('-').collect();
        if range.len() != 2 { continue; }
        let start = u64::from_str_radix(range[0], 16).unwrap_or(0);
        let end   = u64::from_str_radix(range[1], 16).unwrap_or(0);
        let perms = parts[1].to_string();
        let name  = parts.last().unwrap_or(&"").trim().to_string();
        regions.push(MemoryRegion { start, end, perms, name });
    }
    Ok(regions)
}

/// Reads a contiguous memory range from /proc/<pid>/mem.
pub fn read_bytes(pid: u32, addr: u64, len: usize) -> Result<Vec<u8>> {
    let path = format!("/proc/{pid}/mem");
    let mut file = fs::OpenOptions::new().read(true).open(&path)
        .with_context(|| format!("Cannot open {path}"))?;
    file.seek(SeekFrom::Start(addr)).with_context(|| format!("Seek to 0x{addr:x} failed"))?;
    let mut buf = vec![0u8; len];
    file.read_exact(&mut buf).with_context(|| format!("Read at 0x{addr:x} failed"))?;
    Ok(buf)
}

/// Writes bytes to a target process via /proc/<pid>/mem.
pub fn write_bytes(pid: u32, addr: u64, data: &[u8]) -> Result<()> {
    let path = format!("/proc/{pid}/mem");
    let mut file = fs::OpenOptions::new().write(true).open(&path)
        .with_context(|| format!("Cannot open {path} for writing"))?;
    file.seek(SeekFrom::Start(addr)).with_context(|| format!("Seek to 0x{addr:x} failed"))?;
    file.write_all(data).with_context(|| format!("Write at 0x{addr:x} failed"))?;
    Ok(())
}
