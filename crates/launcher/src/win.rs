// SPDX-License-Identifier: AGPL-3.0-only
//! Win32 helpers: multibox mutex release, window tiling, client process
//! lookup and the hook's GM channel.

use std::{collections::HashMap, ffi::c_void, io, mem, ptr};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, DUPLICATE_CLOSE_SOURCE, DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, HWND,
        RECT,
    },
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
    },
    Networking::WinSock::AF_INET,
    System::{
        DataExchange::COPYDATASTRUCT,
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE},
    },
    UI::WindowsAndMessaging::{
        FindWindowExW, FindWindowW, GetWindowTextW, HWND_MESSAGE, ICON_BIG, ICON_SMALL, IMAGE_ICON,
        LR_DEFAULTSIZE, LR_LOADFROMFILE, LoadImageW, SMTO_ABORTIFHUNG, SPI_GETWORKAREA,
        SendMessageTimeoutW, SendMessageW, SystemParametersInfoW, WM_COPYDATA, WM_SETICON,
    },
};

/// Single-instance mutexes the client creates. Closing them inside a running
/// client lets the next one start.
const INSTANCE_MUTEXES: [&str; 2] = ["DarkBlood Recovery", "DarkBlood Online"];

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(
        class: u32,
        info: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> i32;
    fn NtQueryObject(
        handle: HANDLE,
        class: u32,
        info: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> i32;
}

const SYSTEM_EXTENDED_HANDLE_INFORMATION: u32 = 64;
const OBJECT_NAME_INFORMATION: u32 = 1;
const OBJECT_TYPE_INFORMATION: u32 = 2;
const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004_u32 as i32;

#[repr(C)]
struct HandleEntry {
    object: *mut c_void,
    process_id: usize,
    handle: usize,
    granted_access: u32,
    creator_back_trace_index: u16,
    object_type_index: u16,
    attributes: u32,
    reserved: u32,
}

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Handle values the process `pid` holds.
fn process_handles(pid: u32) -> io::Result<Vec<usize>> {
    let mut size = 1usize << 20;
    loop {
        // usize elements keep the buffer aligned for the entry table.
        let mut buffer = vec![0usize; size / mem::size_of::<usize>()];
        let mut needed = 0u32;
        // SAFETY: the buffer is writable for `size` bytes.
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_EXTENDED_HANDLE_INFORMATION,
                buffer.as_mut_ptr().cast(),
                size as u32,
                &mut needed,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            size = (size * 2).max(needed as usize + 0x10000);
            continue;
        }
        if status != 0 {
            return Err(io::Error::other(format!(
                "NtQuerySystemInformation failed: {status:#x}"
            )));
        }
        let count = buffer[0];
        let available = (size - 2 * mem::size_of::<usize>()) / mem::size_of::<HandleEntry>();
        // SAFETY: the header is two pointer-sized fields followed by `count`
        // entries, all inside the buffer the kernel filled.
        let entries = unsafe {
            std::slice::from_raw_parts(
                buffer.as_ptr().add(2).cast::<HandleEntry>(),
                count.min(available),
            )
        };
        return Ok(entries
            .iter()
            .filter(|e| e.process_id == pid as usize)
            .map(|e| e.handle)
            .collect());
    }
}

fn object_string(handle: HANDLE, class: u32) -> String {
    let mut buffer = vec![0usize; 0x1000 / mem::size_of::<usize>()];
    // SAFETY: the buffer is writable for 0x1000 bytes and starts with a UNICODE_STRING.
    unsafe {
        if NtQueryObject(
            handle,
            class,
            buffer.as_mut_ptr().cast(),
            0x1000,
            ptr::null_mut(),
        ) != 0
        {
            return String::new();
        }
        let text = &*buffer.as_ptr().cast::<UnicodeString>();
        if text.buffer.is_null() {
            return String::new();
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(
            text.buffer,
            text.length as usize / 2,
        ))
    }
}

/// Closes the client's single-instance mutexes so another client can start.
pub fn release_instance_mutexes(pid: u32) -> io::Result<Vec<String>> {
    // SAFETY: plain Win32 calls; every duplicated handle is closed.
    unsafe {
        let process = OpenProcess(PROCESS_DUP_HANDLE, 0, pid);
        if process.is_null() {
            return Err(io::Error::last_os_error());
        }
        let me = GetCurrentProcess();
        let mut closed = Vec::new();
        let result = process_handles(pid).map(|handles| {
            for value in handles {
                let mut local: HANDLE = ptr::null_mut();
                if DuplicateHandle(
                    process,
                    value as HANDLE,
                    me,
                    &mut local,
                    0,
                    0,
                    DUPLICATE_SAME_ACCESS,
                ) == 0
                {
                    continue;
                }
                // Only mutants are queried by name: name queries on pipes can block.
                let name = if object_string(local, OBJECT_TYPE_INFORMATION) == "Mutant" {
                    object_string(local, OBJECT_NAME_INFORMATION)
                } else {
                    String::new()
                };
                CloseHandle(local);
                if INSTANCE_MUTEXES.iter().any(|m| name.ends_with(m)) {
                    DuplicateHandle(
                        process,
                        value as HANDLE,
                        ptr::null_mut(),
                        ptr::null_mut(),
                        0,
                        0,
                        DUPLICATE_CLOSE_SOURCE,
                    );
                    closed.push(name.rsplit('\\').next().unwrap_or_default().to_string());
                }
            }
        });
        CloseHandle(process);
        result.map(|()| closed)
    }
}

/// Process IDs of running executables named `exe` (case-insensitive).
pub fn processes_named(exe: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    // SAFETY: the snapshot handle is closed and the entry size is initialized.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot.is_null() || snapshot as isize == -1 {
            return pids;
        }
        let mut entry: PROCESSENTRY32W = mem::zeroed();
        entry.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snapshot, &mut entry);
        while ok != 0 {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case(exe) {
                pids.push(entry.th32ProcessID);
            }
            ok = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    pids
}

/// The primary monitor's work area: left, top, right, bottom.
pub fn work_area() -> (i32, i32, i32, i32) {
    let mut area = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    // SAFETY: SPI_GETWORKAREA writes one RECT.
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0) };
    (area.left, area.top, area.right, area.bottom)
}

/// Window rectangles (x, y, width, height) for `count` clients: one row for
/// two, a 2x2 grid for three or four, keeping roughly 4:3 cells.
pub fn tile_rects(area: (i32, i32, i32, i32), count: usize) -> Vec<(i32, i32, i32, i32)> {
    if count == 0 {
        return Vec::new();
    }
    let (left, top, right, bottom) = area;
    let cols = (count as f64).sqrt().ceil() as usize;
    let rows = count.div_ceil(cols);
    let cell_w = (right - left).max(1) / cols as i32;
    let cell_h = (bottom - top).max(1) / rows as i32;
    (0..count)
        .map(|i| {
            let x = left + (i % cols) as i32 * cell_w;
            let y = top + (i / cols) as i32 * cell_h;
            (x, y, cell_w, cell_h.min(cell_w * 3 / 4))
        })
        .collect()
}

const CHANNEL_MAGIC: usize = 0x0044_4247;
const CHANNEL_TIMEOUT_MS: u32 = 5000;

/// `{client pid: channel window}` for every client whose hook has the GM channel.
pub fn gm_channels() -> HashMap<u32, usize> {
    let mut channels = HashMap::new();
    let class = wide("DarkBloodGmChannel");
    let mut hwnd: HWND = ptr::null_mut();
    loop {
        // SAFETY: message-only window enumeration with a NUL-terminated class name.
        hwnd = unsafe { FindWindowExW(HWND_MESSAGE, hwnd, class.as_ptr(), ptr::null()) };
        if hwnd.is_null() {
            break;
        }
        let mut title = [0u16; 64];
        // SAFETY: the buffer holds 64 UTF-16 units.
        let len = unsafe { GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) };
        let title = String::from_utf16_lossy(&title[..len.max(0) as usize]);
        if let Some(pid) = title
            .strip_prefix("DarkBloodGm:")
            .and_then(|p| p.parse().ok())
        {
            channels.insert(pid, hwnd as usize);
        }
    }
    channels
}

/// The process owning an IPv4 TCP connection with this local port.
pub fn pid_for_local_port(port: u16) -> Option<u32> {
    if port == 0 {
        return None;
    }
    let mut size = 0u32;
    // SAFETY: the first call only reports the required size.
    unsafe {
        GetExtendedTcpTable(
            ptr::null_mut(),
            &mut size,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    let mut buffer = vec![0u32; (size as usize + 4096) / 4];
    let mut size = (buffer.len() * 4) as u32;
    // SAFETY: the buffer is writable for `size` bytes.
    if unsafe {
        GetExtendedTcpTable(
            buffer.as_mut_ptr().cast(),
            &mut size,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    } != 0
    {
        return None;
    }
    let count = buffer[0] as usize;
    let available = (buffer.len() - 1) * 4 / mem::size_of::<MIB_TCPROW_OWNER_PID>();
    // SAFETY: rows follow the 32-bit count inside the filled buffer.
    let rows = unsafe {
        std::slice::from_raw_parts(
            buffer.as_ptr().add(1).cast::<MIB_TCPROW_OWNER_PID>(),
            count.min(available),
        )
    };
    rows.iter()
        .find(|row| u16::from_be(row.dwLocalPort as u16) == port)
        .map(|row| row.dwOwningPid)
}

/// Runs `text` in the client behind `hwnd` as if typed in chat with `%`.
/// Returns the hook's result code.
pub fn send_gm_channel(hwnd: usize, text: &str) -> io::Result<usize> {
    let data: Vec<u16> = text.encode_utf16().collect();
    let copy = COPYDATASTRUCT {
        dwData: CHANNEL_MAGIC,
        cbData: (data.len() * 2) as u32,
        lpData: data.as_ptr().cast_mut().cast(),
    };
    let mut result = 0usize;
    // SAFETY: `copy` and `data` outlive the synchronous SendMessageTimeoutW call.
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd as HWND,
            WM_COPYDATA,
            0,
            &copy as *const COPYDATASTRUCT as isize,
            SMTO_ABORTIFHUNG,
            CHANNEL_TIMEOUT_MS,
            &mut result,
        )
    };
    if sent == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(result)
}

/// Applies `icon_path` (`.ico`) as both small (titlebar) and big (taskbar/Alt-Tab)
/// Win32 icons on the launcher window matching `window_title`.
pub fn apply_window_icon(icon_path: &std::path::Path, window_title: &str) {
    if !icon_path.is_file() {
        return;
    }
    let title_w = wide(window_title);
    let path_w = wide(&icon_path.to_string_lossy());
    // SAFETY: valid NUL-terminated UTF-16 paths and window titles.
    unsafe {
        let hwnd = FindWindowW(ptr::null(), title_w.as_ptr());
        if hwnd.is_null() {
            return;
        }
        let hicon_big = LoadImageW(
            ptr::null_mut(),
            path_w.as_ptr(),
            IMAGE_ICON,
            32,
            32,
            LR_LOADFROMFILE | LR_DEFAULTSIZE,
        );
        if !hicon_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, hicon_big as isize);
        }
        let hicon_small = LoadImageW(
            ptr::null_mut(),
            path_w.as_ptr(),
            IMAGE_ICON,
            16,
            16,
            LR_LOADFROMFILE,
        );
        if !hicon_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hicon_small as isize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_use_a_row_then_a_grid() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(tile_rects(area, 1), [(0, 0, 1920, 1040)]);
        assert_eq!(tile_rects(area, 2), [(0, 0, 960, 720), (960, 0, 960, 720)]);
        let grid = tile_rects(area, 4);
        assert_eq!(grid[3], (960, 520, 960, 520));
        assert!(tile_rects(area, 0).is_empty());
    }
}
