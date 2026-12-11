//! Shared local runtime discovery and identity-bound stop protocol.
//!
//! The Desktop and the planned business CLI both attach to the same per-user
//! supervisor through `<data root>/state/runtime.json`. A runtime identity is
//! trusted only when the per-user lock is held, the published document binds
//! this exact canonical install/data root at the expected control protocol and
//! package version, the published manager PID is alive with the published
//! creation time and packaged image, and — for a ready runtime — the loopback
//! API readiness document reports the same runtime ID. No individual signal
//! (lock, PID, port, or health) is sufficient on its own.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::lifecycle::probe_api_readiness;

pub const CONTROL_PROTOCOL: u32 = 1;
const CONTROL_PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");
// One second beyond the API's nested Semantic Core readiness budget: a slow
// dependency must not read as a missing runtime identity.
const READINESS_TIMEOUT: Duration = Duration::from_secs(4);

/// Exact live identity of one supervisor tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeIdentity {
    pub runtime_id: String,
    pub manager_pid: u32,
    pub manager_start_time: u64,
}

/// The verified condition of an attached (not owned) runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachedCondition {
    Starting,
    Ready,
    Degraded(String),
    Failed(String),
    ShutdownFailed(String),
}

/// One verified runtime this instance attached to but does not own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedRuntime {
    pub identity: RuntimeIdentity,
    pub condition: AttachedCondition,
    pub failure_service: Option<String>,
    pub url: Option<String>,
}

/// Verified discovery outcome for one data root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Discovery {
    /// No live runtime lock; a published status without a lock is stale.
    Stopped { stale_status: bool },
    /// A live, identity-verified runtime this instance may attach to.
    Attached(Box<AttachedRuntime>),
    /// A live lock whose owner could not be verified; never start over it.
    Unverified { code: String },
}

/// The exact roots one client is allowed to attach to and manage.
pub struct RuntimeRoots<'a> {
    pub data_root: &'a Path,
    pub package_root: &'a Path,
    pub supervisor_exe: &'a Path,
    pub package_version: &'a str,
    pub api_port: u16,
}


impl RuntimeRoots<'_> {
    fn stop_path(&self) -> PathBuf {
        self.data_root.join("state").join("stop.json")
    }

    fn lock_path(&self) -> PathBuf {
        self.data_root.join("state").join("runtime.lock")
    }
}

/// Sanitized parsed status document; each field is kept only when it satisfies
/// its own finite rule, so malformed content never becomes an identity.
#[derive(Debug, Clone, Default)]
pub struct RuntimeStatus {
    pub runtime_id: Option<String>,
    pub manager_pid: Option<u32>,
    pub manager_start_time: Option<u64>,
    pub state: Option<String>,
    pub failure_code: Option<String>,
    pub failure_service: Option<String>,
    pub control_protocol: Option<u32>,
    pub package_version: Option<String>,
    pub data_root: Option<String>,
    pub package_root: Option<String>,
    pub url: Option<String>,
}

/// Read and sanitize the shared status document. The document is local state;
/// nothing here proves ownership until `discover` combines every signal.
#[must_use]
pub fn read_status(data_root: &Path) -> Option<RuntimeStatus> {
    let text = std::fs::read_to_string(data_root.join("state").join("runtime.json")).ok()?;
    let document: serde_json::Value = serde_json::from_str(&text).ok()?;
    let object = document.as_object()?;
    let string = |key: &str| {
        object
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    };
    let runtime_id = string("runtimeId").filter(|value| is_runtime_id(value));
    let manager_pid = object
        .get("managerPid")
        .and_then(serde_json::Value::as_u64)
        .and_then(|pid| u32::try_from(pid).ok())
        .filter(|pid| *pid > 0);
    let manager_start_time = object
        .get("managerStartTime")
        .and_then(serde_json::Value::as_u64)
        .filter(|time| *time > 0);
    let state = string("state").filter(|value| {
        matches!(
            value.as_str(),
            "starting" | "ready" | "stopped" | "failed" | "shutdown-failed"
        )
    });
    let control_protocol = object
        .get("controlProtocol")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let failure_code = string("failureCode").filter(|code| crate::lifecycle::is_finite_code(code));
    let failure_service = string("failedService").filter(|service| {
        crate::lifecycle::is_service_name(service)
    });
    Some(RuntimeStatus {
        runtime_id,
        manager_pid,
        manager_start_time,
        state,
        failure_code,
        failure_service,
        control_protocol,
        package_version: string("packageVersion"),
        data_root: string("dataRoot"),
        package_root: string("packageRoot"),
        url: string("url").filter(|url| url.starts_with("http://127.0.0.1:")),
    })
}

#[must_use]
pub fn is_runtime_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn canonical(path: &Path) -> Option<String> {
    let resolved = std::fs::canonicalize(path).ok()?;
    Some(resolved.to_string_lossy().to_ascii_lowercase())
}

fn same_root(published: Option<&str>, expected: &Path) -> bool {
    let (Some(published), Some(expected)) = (published, canonical(expected)) else {
        return false;
    };
    canonical(Path::new(published)).is_some_and(|published| published == expected)
}

fn failed_condition(code: Option<String>, fallback: &str) -> String {
    code.unwrap_or_else(|| fallback.to_string())
}

/// Verify the full shared identity for this exact client.
#[must_use]
pub fn discover(roots: &RuntimeRoots<'_>) -> Discovery {
    let Some(lock_held) = lock_is_held(&roots.lock_path()) else {
        return Discovery::Unverified {
            code: "RUNTIME_LOCK_UNVERIFIED".to_string(),
        };
    };
    let status = read_status(roots.data_root);
    if !lock_held {
        return Discovery::Stopped {
            stale_status: status.is_some(),
        };
    }
    let Some(status) = status else {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    };
    if status.control_protocol != Some(CONTROL_PROTOCOL)
        || status.package_version.as_deref() != Some(roots.package_version)
        || status.package_version.as_deref() != Some(CONTROL_PACKAGE_VERSION)
    {
        return Discovery::Unverified {
            code: "RUNTIME_PROTOCOL_INCOMPATIBLE".to_string(),
        };
    }
    if !same_root(status.data_root.as_deref(), roots.data_root)
        || !same_root(status.package_root.as_deref(), roots.package_root)
    {
        return Discovery::Unverified {
            code: "RUNTIME_INSTANCE_MISMATCH".to_string(),
        };
    }
    let (Some(runtime_id), Some(manager_pid), Some(manager_start_time), Some(state)) = (
        status.runtime_id.clone(),
        status.manager_pid,
        status.manager_start_time,
        status.state.clone(),
    ) else {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    };
    let Some(facts) = process_facts(manager_pid) else {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    };
    if !facts.running
        || facts.start_time != Some(manager_start_time)
        || !facts.matches_image(roots.supervisor_exe)
    {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    }
    let identity = RuntimeIdentity {
        runtime_id,
        manager_pid,
        manager_start_time,
    };
    let condition = match state.as_str() {
        "starting" => AttachedCondition::Starting,
        "ready" => {
            let readiness = probe_api_readiness(roots.api_port, READINESS_TIMEOUT);
            if readiness.http_status != Some(200)
                || readiness.runtime_id.as_deref() != Some(identity.runtime_id.as_str())
            {
                AttachedCondition::Degraded("RUNTIME_READINESS_MISMATCH".to_string())
            } else {
                AttachedCondition::Ready
            }
        }
        "failed" => AttachedCondition::Failed(failed_condition(
            status.failure_code.clone(),
            "RUNTIME_START_FAILED",
        )),
        "shutdown-failed" => AttachedCondition::ShutdownFailed(failed_condition(
            status.failure_code.clone(),
            "GRACEFUL_STOP_TIMEOUT",
        )),
        _ => {
            return Discovery::Unverified {
                code: "RUNTIME_STATE_MISMATCH".to_string(),
            }
        }
    };
    Discovery::Attached(Box::new(AttachedRuntime {
        identity,
        condition,
        failure_service: status.failure_service.clone(),
        url: status.url.clone(),
    }))
}

/// Lightweight liveness: the same lock, status, process identity, and root
/// binding as `discover`, without a readiness HTTP request.
#[must_use]
pub fn is_identity_alive(roots: &RuntimeRoots<'_>, identity: &RuntimeIdentity) -> bool {
    if lock_is_held(&roots.lock_path()) != Some(true) {
        return false;
    }
    let Some(status) = read_status(roots.data_root) else {
        return false;
    };
    if status.control_protocol != Some(CONTROL_PROTOCOL)
        || status.package_version.as_deref() != Some(roots.package_version)
        || !matches!(
            status.state.as_deref(),
            Some("starting" | "ready" | "failed" | "shutdown-failed")
        )
        || status.runtime_id.as_deref() != Some(identity.runtime_id.as_str())
        || status.manager_pid != Some(identity.manager_pid)
        || status.manager_start_time != Some(identity.manager_start_time)
        || !same_root(status.data_root.as_deref(), roots.data_root)
        || !same_root(status.package_root.as_deref(), roots.package_root)
    {
        return false;
    }
    process_facts(identity.manager_pid).is_some_and(|facts| {
        facts.running
            && facts.start_time == Some(identity.manager_start_time)
            && facts.matches_image(roots.supervisor_exe)
    })
}

/// Whether the exact attached tree still reports ready through its own API.
#[must_use]
pub fn is_identity_ready(roots: &RuntimeRoots<'_>, identity: &RuntimeIdentity) -> bool {
    if !is_identity_alive(roots, identity) {
        return false;
    }
    if read_status(roots.data_root).and_then(|status| status.state) != Some("ready".to_string()) {
        return false;
    }
    let readiness = probe_api_readiness(roots.api_port, READINESS_TIMEOUT);
    readiness.http_status == Some(200)
        && readiness.runtime_id.as_deref() == Some(identity.runtime_id.as_str())
}

/// Identity change and write failures for the shared stop protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopFailure {
    IdentityChanged,
    WriteFailed,
}

impl StopFailure {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            StopFailure::IdentityChanged => "RUNTIME_IDENTITY_CHANGED",
            StopFailure::WriteFailed => "STOP_REQUEST_WRITE_FAILED",
        }
    }
}

fn status_matches(roots: &RuntimeRoots<'_>, identity: &RuntimeIdentity) -> bool {
    read_status(roots.data_root).is_some_and(|status| {
        status.control_protocol == Some(CONTROL_PROTOCOL)
            && status.package_version.as_deref() == Some(roots.package_version)
            && status.package_version.as_deref() == Some(CONTROL_PACKAGE_VERSION)
            && matches!(
                status.state.as_deref(),
                Some("starting" | "ready" | "failed" | "shutdown-failed")
            )
            && status.runtime_id.as_deref() == Some(identity.runtime_id.as_str())
            && status.manager_pid == Some(identity.manager_pid)
            && status.manager_start_time == Some(identity.manager_start_time)
            && same_root(status.data_root.as_deref(), roots.data_root)
            && same_root(status.package_root.as_deref(), roots.package_root)
    })
}

/// Atomically publish one identity-bound `stop.json` request.
///
/// The manager consumes the file only when its own runtime ID and manager PID
/// match, so a request written during an identity change can never stop a
/// different tree. Rechecking the published identity around the atomic rename
/// keeps a stale caller from even writing the file.
pub fn request_stop(
    roots: &RuntimeRoots<'_>,
    identity: &RuntimeIdentity,
) -> Result<(), StopFailure> {
    if !status_matches(roots, identity) {
        return Err(StopFailure::IdentityChanged);
    }
    let state_dir = roots.data_root.join("state");
    let stop_path = roots.stop_path();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = state_dir.join(format!(
        "stop.json.{}.{}.tmp",
        identity.manager_pid, nonce
    ));
    let content = serde_json::json!({
        "controlProtocol": CONTROL_PROTOCOL,
        "runtimeId": identity.runtime_id.as_str(),
        "managerPid": identity.manager_pid,
    })
    .to_string();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|_| StopFailure::WriteFailed)?;
    use std::io::Write as _;
    if file.write_all(content.as_bytes()).is_err() || file.sync_all().is_err() {
        drop(file);
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::WriteFailed);
    }
    drop(file);
    if !status_matches(roots, identity) {
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::IdentityChanged);
    }
    if atomic_replace(&temporary, &stop_path).is_err() {
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::WriteFailed);
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct ProcessFacts {
    running: bool,
    start_time: Option<u64>,
    image: Option<PathBuf>,
}

impl ProcessFacts {
    fn matches_image(&self, expected: &Path) -> bool {
        match (&self.image, canonical(expected)) {
            (Some(image), Some(expected)) => canonical(image)
                .is_some_and(|image| image == expected),
            // Without a readable image the process identity is not proven.
            _ => false,
        }
    }
}

#[cfg(windows)]
fn process_facts(pid: u32) -> Option<ProcessFacts> {
    use std::os::windows::ffi::OsStringExt as _;

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_TIMEOUT: u32 = 0x102;
    let process = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,
            0,
            pid,
        )
    };
    if process == 0 {
        return None;
    }
    let running = unsafe { WaitForSingleObject(process, 0) } == WAIT_TIMEOUT;
    let mut created = FileTime::default();
    let mut exited = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();
    let times = unsafe {
        GetProcessTimes(
            process,
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    } != 0;
    let mut image: Option<PathBuf> = None;
    if running {
        let mut buffer = vec![0_u16; 32_768];
        let mut length = buffer.len() as u32;
        if unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) } != 0
            && length > 0
            && (length as usize) <= buffer.len()
        {
            let length = if buffer[length as usize - 1] == 0 {
                length as usize - 1
            } else {
                length as usize
            };
            let path = std::ffi::OsString::from_wide(&buffer[..length]);
            image = Some(PathBuf::from(path));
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
fn process_facts(_pid: u32) -> Option<ProcessFacts> {
    None
}

#[cfg(windows)]
fn lock_is_held(path: &Path) -> Option<bool> {
    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x0000_0001;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x0000_0002;
    const ERROR_LOCK_VIOLATION: u32 = 33;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    // A missing lock file means no runtime has ever claimed this data root (or
    // the state directory was never created): that is `stopped`, not an
    // undecidable probe. Only an unreadable existing file fails closed.
    let file = match options.open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    };
    if file.metadata().ok()?.len() == 0 {
        file.set_len(1).ok()?;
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
    } else {
        let error = unsafe { GetLastError() };
        if error == ERROR_LOCK_VIOLATION {
            Some(true)
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
fn lock_is_held(_path: &Path) -> Option<bool> {
    None
}

#[cfg(windows)]
fn atomic_replace(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt as _;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let wide = |path: &Path| -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let source = wide(source);
    let destination = wide(destination);
    if unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn atomic_replace(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::fs::rename(source, destination)
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default)]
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
        flags: u32,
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
}

#[cfg(test)]
mod tests {
    use super::{Discovery, RuntimeRoots, CONTROL_PROTOCOL};

    fn roots<'a>(
        data: &'a std::path::Path,
        package: &'a std::path::Path,
        exe: &'a std::path::Path,
    ) -> RuntimeRoots<'a> {
        RuntimeRoots {
            data_root: data,
            package_root: package,
            supervisor_exe: exe,
            package_version: "1.0.1",
            api_port: 1,
        }
    }

    #[test]
    fn missing_status_without_lock_is_stopped() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("projecta-runtime-control-{unique}"));
        std::fs::create_dir_all(root.join("state")).expect("state dir");
        std::fs::write(root.join("state").join("runtime.lock"), []).expect("unlocked file");
        let supervisor_exe = root.join("ProjectaLocal.exe");
        let runtime_roots = roots(&root, &root, &supervisor_exe);
        assert_eq!(
            super::discover(&runtime_roots),
            Discovery::Stopped { stale_status: false }
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn status_reader_requires_finite_identity_fields() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("projecta-runtime-status-{unique}"));
        let state = root.join("state");
        std::fs::create_dir_all(&state).expect("state dir");
        let status_path = state.join("runtime.json");
        std::fs::write(
            &status_path,
            serde_json::json!({
                "controlProtocol": CONTROL_PROTOCOL,
                "packageVersion": "1.0.1",
                "runtimeId": "3c9fe23bc69b4be0a2c5cfa4859b074a",
                "managerPid": 42,
                "managerStartTime": 1234,
                "state": "ready",
                "dataRoot": root.to_string_lossy(),
                "packageRoot": root.to_string_lossy(),
                "url": "http://127.0.0.1:18732/"
            })
            .to_string(),
        )
        .expect("valid status");

        let valid = super::read_status(&root).expect("valid status document");
        assert_eq!(
            valid.runtime_id.as_deref(),
            Some("3c9fe23bc69b4be0a2c5cfa4859b074a")
        );
        assert_eq!(valid.manager_pid, Some(42));
        assert_eq!(valid.manager_start_time, Some(1234));
        assert_eq!(valid.state.as_deref(), Some("ready"));

        std::fs::write(
            &status_path,
            serde_json::json!({
                "runtimeId": "3C9FE23BC69B4BE0A2C5CFA4859B074A",
                "managerPid": 0,
                "managerStartTime": 0,
                "state": "ready-ish"
            })
            .to_string(),
        )
        .expect("invalid status");
        let invalid = super::read_status(&root).expect("parseable status document");
        assert!(invalid.runtime_id.is_none());
        assert!(invalid.manager_pid.is_none());
        assert!(invalid.manager_start_time.is_none());
        assert!(invalid.state.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stop_request_is_bound_to_protocol_roots_and_manager_creation_time() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let data_root = std::env::temp_dir().join(format!("projecta-runtime-stop-{unique}"));
        let package_root = data_root.join("package");
        std::fs::create_dir_all(data_root.join("state")).expect("state dir");
        std::fs::create_dir_all(&package_root).expect("package dir");
        let supervisor_exe = package_root.join("ProjectaLocal.exe");
        let runtime_roots = roots(&data_root, &package_root, &supervisor_exe);
        let identity = super::RuntimeIdentity {
            runtime_id: "3c9fe23bc69b4be0a2c5cfa4859b074a".to_string(),
            manager_pid: 42,
            manager_start_time: 1234,
        };
        let status_path = data_root.join("state").join("runtime.json");
        let status = |manager_start_time: u64, protocol: u32| {
            serde_json::json!({
                "controlProtocol": protocol,
                "packageVersion": env!("CARGO_PKG_VERSION"),
                "runtimeId": identity.runtime_id,
                "managerPid": identity.manager_pid,
                "managerStartTime": manager_start_time,
                "state": "ready",
                "dataRoot": data_root.to_string_lossy(),
                "packageRoot": package_root.to_string_lossy()
            })
            .to_string()
        };
        std::fs::write(&status_path, status(1234, CONTROL_PROTOCOL)).expect("runtime status");

        assert_eq!(super::request_stop(&runtime_roots, &identity), Ok(()));
        let stop_path = data_root.join("state").join("stop.json");
        let stop_request: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&stop_path).expect("stop request"))
                .expect("stop request JSON");
        assert_eq!(stop_request["controlProtocol"], CONTROL_PROTOCOL);
        assert_eq!(stop_request["runtimeId"], identity.runtime_id);
        assert_eq!(stop_request["managerPid"], identity.manager_pid);

        let prior_stop = std::fs::read(&stop_path).expect("published stop request");
        std::fs::write(&status_path, status(1235, CONTROL_PROTOCOL)).expect("changed manager");
        assert_eq!(
            super::request_stop(&runtime_roots, &identity),
            Err(super::StopFailure::IdentityChanged)
        );
        assert_eq!(
            std::fs::read(&stop_path).expect("unchanged stop request"),
            prior_stop
        );
        std::fs::write(&status_path, status(1234, CONTROL_PROTOCOL + 1)).expect("changed protocol");
        assert_eq!(
            super::request_stop(&runtime_roots, &identity),
            Err(super::StopFailure::IdentityChanged)
        );
        let _ = std::fs::remove_dir_all(&data_root);
    }

    #[test]
    fn control_protocol_matches_the_launcher_contract() {
        assert_eq!(CONTROL_PROTOCOL, 1);
    }
}
