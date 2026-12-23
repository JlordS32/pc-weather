use pc_weather::culprit::Process;
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

pub fn list() -> Vec<Process> {
    let mut processes = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return processes;
        }
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut has_more = Process32FirstW(snapshot, &mut entry) != 0;
        while has_more {
            processes.extend(look_at(&entry));
            has_more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    processes
}

unsafe fn look_at(entry: &PROCESSENTRY32W) -> Option<Process> {
    let pid = entry.th32ProcessID;
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if pid == 0 || handle.is_null() {
        return None;
    }
    let (mut born, mut died, mut kernel, mut user): (FILETIME, FILETIME, FILETIME, FILETIME) = zeroed();
    GetProcessTimes(handle, &mut born, &mut died, &mut kernel, &mut user);
    let mut memory: PROCESS_MEMORY_COUNTERS = zeroed();
    K32GetProcessMemoryInfo(handle, &mut memory, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
    CloseHandle(handle);

    let length = entry.szExeFile.iter().position(|letter| *letter == 0).unwrap_or(entry.szExeFile.len());
    let file = String::from_utf16_lossy(&entry.szExeFile[..length]);
    let name = file.strip_suffix(".exe").unwrap_or(&file).to_string();
    let seconds = |time: FILETIME| ((time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64) as f64 / 1.0e7;
    Some(Process { pid, name, cpu_seconds: seconds(kernel) + seconds(user), memory: memory.PagefileUsage as u64 })
}
