//! Windows process and memory I/O backend.

use super::{MemoryRegion, ProcessInfo};
use anyhow::{bail, Context, Result};
use windows::{
    Win32::Foundation::{CloseHandle, HANDLE},
    Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory},
    Win32::System::Memory::{
        VirtualQueryEx, MEMORY_BASIC_INFORMATION, MEM_COMMIT,
        PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
        PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
    },
    Win32::System::ProcessStatus::{EnumProcesses, GetModuleBaseNameW, GetMappedFileNameW},
    Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION,
        PROCESS_VM_READ, PROCESS_VM_WRITE,
    },
};

fn open_process_rw(pid: u32) -> Result<HANDLE> {
    unsafe {
        OpenProcess(
            PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION | PROCESS_QUERY_INFORMATION,
            false, pid,
        )
    }.context("OpenProcess failed — try running as Administrator")
}

pub fn list_processes() -> Result<Vec<ProcessInfo>> {
    let mut pids = vec![0u32; 1024];
    let mut bytes_returned = 0u32;
    unsafe {
        EnumProcesses(
            pids.as_mut_ptr(),
            (pids.len() * std::mem::size_of::<u32>()) as u32,
            &mut bytes_returned,
        )?;
    }
    let count = bytes_returned as usize / std::mem::size_of::<u32>();
    pids.truncate(count);

    let mut procs = Vec::new();
    for pid in pids {
        if pid == 0 { continue; }
        let handle = unsafe {
            OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid)
        };
        let Ok(handle) = handle else { continue };
        let mut name_buf = [0u16; 260];
        let len = unsafe { GetModuleBaseNameW(handle, None, &mut name_buf) };
        let name = if len > 0 {
            String::from_utf16_lossy(&name_buf[..len as usize])
        } else {
            format!("<pid {pid}>")
        };
        unsafe { let _ = CloseHandle(handle); }
        procs.push(ProcessInfo { pid, name });
    }
    procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(procs)
}

pub fn get_memory_regions(pid: u32) -> Result<Vec<MemoryRegion>> {
    let handle = open_process_rw(pid)?;
    let mut regions = Vec::new();
    let mut addr: u64 = 0;

    loop {
        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let ret = unsafe {
            VirtualQueryEx(handle, Some(addr as *const _), &mut mbi,
                std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if ret == 0 { break; }

        let start = mbi.BaseAddress as u64;
        let end   = start + mbi.RegionSize as u64;

        if mbi.State == MEM_COMMIT {
            let prot      = mbi.Protect.0;
            let guarded   = (prot & PAGE_GUARD.0)    != 0;
            let noaccess  = (prot & PAGE_NOACCESS.0) != 0;
            let base_prot = prot & 0xFF;
            let readable  = !guarded && !noaccess && (
                base_prot == PAGE_READONLY.0          ||
                base_prot == PAGE_READWRITE.0         ||
                base_prot == PAGE_WRITECOPY.0         ||
                base_prot == PAGE_EXECUTE_READ.0      ||
                base_prot == PAGE_EXECUTE_READWRITE.0 ||
                base_prot == PAGE_EXECUTE_WRITECOPY.0
            );
            let writable  = !guarded && (
                base_prot == PAGE_READWRITE.0         ||
                base_prot == PAGE_WRITECOPY.0         ||
                base_prot == PAGE_EXECUTE_READWRITE.0 ||
                base_prot == PAGE_EXECUTE_WRITECOPY.0
            );
            let perms = format!("{}{}", if readable {"R"} else {"-"}, if writable {"W"} else {"-"});

            let mut name_buf = [0u16; 512];
            let name = unsafe {
                let len = GetMappedFileNameW(handle, mbi.BaseAddress, &mut name_buf);
                if len > 0 {
                    String::from_utf16_lossy(&name_buf[..len as usize])
                        .split('\\').last().unwrap_or("").to_string()
                } else { String::new() }
            };
            regions.push(MemoryRegion { start, end, perms, name });
        }

        addr = end;
        if addr == 0 { break; }
    }

    unsafe { let _ = CloseHandle(handle); }
    Ok(regions)
}

/// Open a handle once and read many addresses — used by the parallel scanner.
/// Each rayon worker thread calls this independently with the same pid,
/// getting its own handle so there's no contention.
pub fn read_bytes(pid: u32, addr: u64, len: usize) -> Result<Vec<u8>> {
    let handle = open_process_rw(pid)?;
    let mut buf = vec![0u8; len];
    let mut read = 0usize;
    let ok = unsafe {
        ReadProcessMemory(handle, addr as *const _, buf.as_mut_ptr() as *mut _, len, Some(&mut read))
    };
    unsafe { let _ = CloseHandle(handle); }
    if ok.is_err() || read != len { bail!("ReadProcessMemory failed at 0x{addr:x}"); }
    Ok(buf)
}

pub fn write_bytes(pid: u32, addr: u64, data: &[u8]) -> Result<()> {
    let handle = open_process_rw(pid)?;
    let mut written = 0usize;
    let ok = unsafe {
        WriteProcessMemory(handle, addr as *mut _, data.as_ptr() as *const _, data.len(), Some(&mut written))
    };
    unsafe { let _ = CloseHandle(handle); }
    if ok.is_err() || written != data.len() { bail!("WriteProcessMemory failed at 0x{addr:x}"); }
    Ok(())
}

