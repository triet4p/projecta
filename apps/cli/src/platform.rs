//! Windows-local process and file facts the runtime discovery relies on:
//! whether the per-user lock is held, and whether a manager PID is the
//! published process (creation time plus packaged image). These probes only
//! observe; they never signal or mutate another process.
use std::path::{Path, PathBuf};
#[derive(Debug, Clone)]
pub(crate) struct ProcessFacts {
    pub(crate) running: bool,
    pub(crate) start_time: Option<u64>,
    pub(crate) image: Option<PathBuf>,
}

#[cfg(windows)]
pub(crate) fn process_facts(pid: u32) -> Option<ProcessFacts> {
    use std::os::windows::ffi::OsStringExt as _;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_TIMEOUT: u32 = 0x102;
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, pid) };
    if process == 0 {
        return None;
    }
    let running = unsafe { WaitForSingleObject(process, 0) } == WAIT_TIMEOUT;
    let mut created = FileTime::default();
    let mut exited = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();
    let times =
        unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) } != 0;
    let mut image = None;
    if running {
        let mut buffer = vec![0_u16; 32_768];
        let mut length = buffer.len() as u32;
        if unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) } != 0
            && length > 0
            && (length as usize) <= buffer.len()
        {
            let count = (length as usize).min(buffer.len());
            let count = if count > 0 && buffer[count - 1] == 0 {
                count - 1
            } else {
                count
            };
            image = Some(PathBuf::from(std::ffi::OsString::from_wide(
                &buffer[..count],
            )));
        }
    }
    unsafe {
        CloseHandle(process);
    }
    Some(ProcessFacts {
        running,
        start_time: times.then_some((u64::from(created.high) << 32) | u64::from(created.low)),
        image,
    })
}

#[cfg(not(windows))]
pub(crate) fn process_facts(_pid: u32) -> Option<ProcessFacts> {
    None
}

#[cfg(windows)]
pub(crate) fn lock_is_held(path: &Path) -> Option<bool> {
    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    const ERROR_LOCK_VIOLATION: u32 = 33;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    let file = match options.open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    };
    if file.metadata().ok().is_some_and(|meta| meta.len() == 0) && file.set_len(1).is_err() {
        return None;
    }
    use std::os::windows::io::AsRawHandle as _;
    let handle = file.as_raw_handle() as isize;
    let mut overlapped = Overlapped::default();
    let locked = unsafe {
        LockFileEx(
            handle,
            LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
            0,
            1,
            0,
            &mut overlapped,
        )
    } != 0;
    if locked {
        unsafe {
            UnlockFileEx(handle, 0, 1, 0, &mut overlapped);
        }
        Some(false)
    } else if unsafe { GetLastError() } == ERROR_LOCK_VIOLATION {
        Some(true)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub(crate) fn lock_is_held(_path: &Path) -> Option<bool> {
    None
}
#[cfg(windows)]
pub(crate) fn atomic_replace(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt as _;
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let wide = |path: &Path| -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let source_wide = wide(source);
    let destination_wide = wide(destination);
    if unsafe {
        MoveFileExW(
            source_wide.as_ptr(),
            destination_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn atomic_replace(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::fs::rename(source, destination)
}
#[cfg(windows)]
#[derive(Debug, Default)]
#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[cfg(windows)]
#[derive(Debug, Default)]
#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    event: isize,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
    fn GetProcessTimes(
        process: isize,
        creation: *mut FileTime,
        exit: *mut FileTime,
        kernel: *mut FileTime,
        user: *mut FileTime,
    ) -> i32;
    fn QueryFullProcessImageNameW(
        process: isize,
        flags: i32,
        buffer: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn LockFileEx(
        handle: isize,
        flags: u32,
        reserved: u32,
        bytes_low: u32,
        bytes_high: u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn UnlockFileEx(
        handle: isize,
        reserved: u32,
        bytes_low: u32,
        bytes_high: u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    fn GetLastError() -> u32;
    fn GetStdHandle(which: u32) -> isize;
    fn GetHandleInformation(handle: isize, flags: *mut u32) -> i32;
    fn SetHandleInformation(handle: isize, mask: u32, flags: u32) -> i32;
}

/// RAII guard that clears `HANDLE_FLAG_INHERIT` on this process's standard
/// handles for the guard's lifetime.
///
/// `Command` spawns with handle inheritance enabled so the child's explicit
/// (null) standard handles pass through; without this guard the child would
/// also inherit *our* original stdout/stderr handles when they are pipes,
/// and every descendant holding that write end would keep a capturing
/// caller's pipe open long after this process exits.
#[cfg(windows)]
pub(crate) struct StdioInheritanceSuspended {
    cleared: Vec<isize>,
}

#[cfg(windows)]
impl StdioInheritanceSuspended {
    pub(crate) fn new() -> Self {
        const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;
        let mut cleared = Vec::new();
        for which in [u32::MAX - 9, u32::MAX - 10, u32::MAX - 11] {
            // STD_INPUT_HANDLE / STD_OUTPUT_HANDLE / STD_ERROR_HANDLE
            let handle = unsafe { GetStdHandle(which) };
            if handle == 0 || handle == -1 {
                continue;
            }
            let mut flags: u32 = 0;
            if unsafe { GetHandleInformation(handle, &mut flags) } != 0
                && flags & HANDLE_FLAG_INHERIT != 0
                && unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) } != 0
            {
                cleared.push(handle);
            }
        }
        Self { cleared }
    }
}

#[cfg(windows)]
impl Drop for StdioInheritanceSuspended {
    fn drop(&mut self) {
        const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;
        for handle in &self.cleared {
            unsafe {
                SetHandleInformation(*handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
            }
        }
    }
}

#[cfg(not(windows))]
pub(crate) struct StdioInheritanceSuspended;

#[cfg(not(windows))]
impl StdioInheritanceSuspended {
    pub(crate) fn new() -> Self {
        Self
    }
}

/// Test-only lock holder: keeps the byte lock held for as long as the
/// returned file lives, so fixtures can publish a verifiably locked root.
#[cfg(test)]
#[cfg(windows)]
pub(crate) fn hold_lock(path: &Path) -> std::fs::File {
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true);
    let file = options.open(path).expect("lock fixture opens");
    if file.metadata().expect("lock fixture metadata").len() == 0 {
        file.set_len(1).expect("lock fixture sizes");
    }
    use std::os::windows::io::AsRawHandle as _;
    let handle = file.as_raw_handle() as isize;
    let mut overlapped = Overlapped::default();
    let locked =
        unsafe { LockFileEx(handle, LOCKFILE_EXCLUSIVE_LOCK, 0, 1, 0, &mut overlapped) } != 0;
    assert!(locked, "lock fixture must hold the byte lock");
    file
}

#[cfg(all(test, windows))]
mod tests {
    use super::{GetHandleInformation, GetStdHandle, StdioInheritanceSuspended};

    fn inherit_flag(handle: isize) -> Option<u32> {
        let mut flags: u32 = 0;
        (unsafe { GetHandleInformation(handle, &mut flags) } != 0).then_some(flags & 1)
    }

    #[test]
    fn guard_clears_and_restores_std_handle_inheritance() {
        // STD_OUTPUT_HANDLE only: the test harness owns the others.
        let handle = unsafe { GetStdHandle(u32::MAX - 10) };
        if handle == 0 || handle == -1 {
            return;
        }
        let before = inherit_flag(handle);
        {
            let _guard = StdioInheritanceSuspended::new();
            assert_eq!(inherit_flag(handle), Some(0));
        }
        assert_eq!(inherit_flag(handle), before);
    }
}
