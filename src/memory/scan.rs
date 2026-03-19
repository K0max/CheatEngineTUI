//! Scanning logic (parallel via rayon)

use rayon::prelude::*;
use super::types::{ScanResult, MemoryRegion, ScanType};

/// Chunk size per rayon task: 32 MB is a good balance between
/// parallelism granularity and syscall overhead.
const CHUNK_SIZE: usize = 32 * 1024 * 1024;

/// Scan a single contiguous byte slice for needle, returning matching offsets.
/// This is pure CPU work — no syscalls — so it runs efficiently on worker threads.
fn scan_buf(buf: &[u8], base_addr: u64, needle: &[u8], region_name: &str) -> Vec<ScanResult> {
    let sz = needle.len();
    let mut results = Vec::new();
    let mut offset = 0;
    while offset + sz <= buf.len() {
        if buf[offset..offset + sz] == *needle {
            results.push(ScanResult {
                addr: base_addr + offset as u64,
                value_bytes: buf[offset..offset + sz].to_vec(),
                region_name: region_name.to_string(),
            });
        }
        offset += sz; // aligned scan
    }
    results
}

/// Performs the initial full-memory scan over readable regions.
pub fn first_scan(
    pid: u32,
    needle: &[u8],
    _scan_type: &ScanType,
    regions: &[MemoryRegion],
) -> anyhow::Result<Vec<ScanResult>> {
    // Build a flat list of (addr, len, region_name) chunks to scan in parallel.
    let chunks: Vec<(u64, usize, String)> = regions
        .iter()
        .filter(|r| r.is_readable())
        .flat_map(|r| {
            let size = r.size() as usize;
            let mut v = Vec::new();
            let mut off = 0usize;
            while off < size {
                let len = CHUNK_SIZE.min(size - off);
                v.push((r.start + off as u64, len, r.name.clone()));
                off += len;
            }
            v
        })
        .collect();

    // Parallel scan: each chunk is read and scanned independently.
    let results: Vec<ScanResult> = chunks
        .par_iter()
        .flat_map(|(addr, len, name)| {
            // Each thread reads its own chunk — no shared mutable state
            let data = match super::platform::read_bytes(pid, *addr, *len) {
                Ok(d) => d,
                Err(_) => return vec![],
            };
            scan_buf(&data, *addr, needle, name)
        })
        .collect();

    Ok(results)
}

/// Performs a narrowing scan by re-reading only previous match addresses.
pub fn next_scan(
    pid: u32,
    needle: &[u8],
    scan_type: &ScanType,
    previous: &[ScanResult],
) -> anyhow::Result<Vec<ScanResult>> {
    let sz = scan_type.byte_size();

    // Narrowing scans are also parallel — each address is independent
    let results: Vec<ScanResult> = previous
        .par_iter()
        .filter_map(|prev| {
            let bytes = super::platform::read_bytes(pid, prev.addr, sz).ok()?;
            if bytes == needle {
                Some(ScanResult {
                    addr: prev.addr,
                    value_bytes: bytes,
                    region_name: prev.region_name.clone(),
                })
            } else {
                None
            }
        })
        .collect();

    Ok(results)
}

pub fn refresh_results(pid: u32, scan_type: &ScanType, results: &mut Vec<ScanResult>) {
    let sz = scan_type.byte_size();
    for r in results.iter_mut() {
        if let Ok(bytes) = super::platform::read_bytes(pid, r.addr, sz) { r.value_bytes = bytes; }
    }
}
