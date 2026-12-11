//! Explicit lifecycle control over the shared supervisor.
//!
//! `runtime start` is the only path that spawns anything: it launches the
//! existing packaged (or source) supervisor detached, then re-discovers
//! until the published tree is ready. Two clients starting at once converge
//! on the winner's published identity instead of creating a second tree.
//! `runtime stop` publishes one identity-bound request and waits for the
//! verified stopped state.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::envelope::{CliError, EXIT_CONFLICT, EXIT_NOT_READY, EXIT_UNEXPECTED};
use crate::roots::{Roots, SupervisorKind};
use crate::runtime::{discover, request_stop, status_payload, Discovery, StopFailure};

const POLL_INTERVAL: Duration = Duration::from_millis(500);
/// How long a stop poll tolerates an unverified view before failing closed;
/// the supervisor publishes its final `stopped` document just before
/// releasing the lock, so the transition can briefly look unverified.
const STOP_UNVERIFIED_GRACE: Duration = Duration::from_secs(10);

/// Spawn the existing supervisor detached, in its own process group, with no
/// console window and no inherited streams. Breakaway from the caller's job
/// is attempted first so a short-lived client cannot take the runtime down
/// when it exits; Windows refuses breakaway from a non-breakaway job, in
/// which case the same detached start is retried without that flag.
fn spawn_supervisor(roots: &Roots) -> Result<Child, CliError> {
    let launch_unavailable = |detail: String| {
        CliError::new(
            EXIT_UNEXPECTED,
            "RUNTIME_LAUNCH_UNAVAILABLE",
            format!("The shared supervisor could not be started. {detail}"),
        )
    };
    let data_root = roots
        .data_root
        .clone()
        .ok_or_else(|| launch_unavailable("No per-user data root is configured.".to_string()))?;
    let (program, args, cwd, envs, remove_launcher_envs): (
        PathBuf,
        Vec<std::ffi::OsString>,
        PathBuf,
        Vec<(std::ffi::OsString, std::ffi::OsString)>,
        bool,
    ) = match &roots.supervisor {
        Some(SupervisorKind::Packaged(exe)) => {
            let local_app_data = data_root
                .parent()
                .filter(|_| data_root.file_name().is_some_and(|name| name == "Projecta"))
                .ok_or_else(|| {
                    CliError::new(
                        EXIT_CONFLICT,
                        "RUNTIME_INSTANCE_MISMATCH",
                        "The packaged supervisor only supports the per-user Projecta data root.",
                    )
                })?
                .to_path_buf();
            let package_root = exe
                .parent()
                .map_or_else(|| data_root.clone(), Path::to_path_buf);
            (
                exe.clone(),
                vec![std::ffi::OsString::from("start")],
                package_root,
                vec![(
                    std::ffi::OsString::from("LOCALAPPDATA"),
                    local_app_data.into_os_string(),
                )],
                true,
            )
        }
        Some(SupervisorKind::Source { root, script }) => (
            PathBuf::from("python"),
            vec![
                std::ffi::OsString::from("-X"),
                std::ffi::OsString::from("utf8"),
                std::ffi::OsString::from(script),
                std::ffi::OsString::from("start"),
            ],
            root.clone(),
            vec![
                (
                    std::ffi::OsString::from("PROJECTA_LAUNCHER_PACKAGE_ROOT"),
                    root.clone().into_os_string(),
                ),
                (
                    std::ffi::OsString::from("PROJECTA_LAUNCHER_DATA_ROOT"),
                    data_root.clone().into_os_string(),
                ),
            ],
            false,
        ),
        None => {
            return Err(launch_unavailable(
                "No packaged or source supervisor was found for this installation.".to_string(),
            ));
        }
    };

    let build = |breakaway: bool| -> Command {
        let mut command = Command::new(&program);
        command
            .args(&args)
            .current_dir(&cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for (key, value) in &envs {
            command.env(key, value);
        }
        if remove_launcher_envs {
            command.env_remove("PROJECTA_LAUNCHER_PACKAGE_ROOT");
            command.env_remove("PROJECTA_LAUNCHER_DATA_ROOT");
            command.env_remove("PROJECTA_DESKTOP_PACKAGE_ROOT");
        }
        #[cfg(windows)]
        {
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
            let mut flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
            if breakaway {
                flags |= CREATE_BREAKAWAY_FROM_JOB;
            }
            use std::os::windows::process::CommandExt as _;
            command.creation_flags(flags);
        }
        command
    };

    // Keep this process's own (possibly piped) standard handles out of the
    // supervisor tree: only its explicit null handles may be inherited.
    let _stdio_guard = crate::platform::StdioInheritanceSuspended::new();
    match build(true).spawn() {
        Ok(child) => Ok(child),
        Err(first) => {
            let _ = &first;
            build(false)
                .spawn()
                .map_err(|error| launch_unavailable(format!("{error}")))
        }
    }
}

/// Outcome of an explicit start: the verified ready discovery and whether
/// this client spawned the supervisor (versus attaching to a peer's tree).
pub struct StartOutcome {
    pub discovery: Discovery,
    pub spawned: bool,
}

fn not_ready(code: &str, message: impl Into<String>) -> CliError {
    CliError::new(EXIT_NOT_READY, code, message)
}

fn conflict(code: &str, message: impl Into<String>) -> CliError {
    CliError::new(EXIT_CONFLICT, code, message)
}

/// Explicitly start or attach, then return once the shared runtime is ready.
pub fn start_runtime(
    roots: &Roots,
    api_port: u16,
    deadline: Duration,
) -> Result<StartOutcome, CliError> {
    let started = Instant::now();
    let mut spawned = false;
    let mut child: Option<Child> = None;
    let mut child_exited = false;
    loop {
        let discovery = discover(roots, api_port);
        match &discovery {
            Discovery::Ready(identity) => {
                // Report "spawned" only when this client's own supervisor
                // child is the tree that became ready: still running (the
                // packaged bootloader stays alive beside its worker), or
                // exactly the verified manager process (source supervisor).
                // A losing concurrent starter's child exits while the
                // winner's tree starts, so it reports attached instead.
                let child_pid = child.as_ref().map(Child::id);
                let child_running = match child.as_mut() {
                    Some(running_child) => matches!(running_child.try_wait(), Ok(None)),
                    None => false,
                };
                let spawned =
                    effective_spawned(spawned, child_pid, child_running, identity.manager_pid);
                return Ok(StartOutcome { discovery, spawned });
            }
            Discovery::Unverified { code } => {
                return Err(conflict(
                    code,
                    "The shared runtime identity could not be verified; no start was completed.",
                ));
            }
            Discovery::Failed { code, .. } | Discovery::ShutdownFailed { code, .. } => {
                return Err(not_ready(
                    code,
                    "The existing shared runtime is not ready; stop it before starting again.",
                ));
            }
            Discovery::Starting(_) | Discovery::Degraded { .. } => {}
            Discovery::Stopped { .. } => {
                if child.is_none() && !spawned {
                    child = Some(spawn_supervisor(roots)?);
                    spawned = true;
                } else if child_exited {
                    return Err(not_ready(
                        "RUNTIME_START_FAILED",
                        "The supervisor exited before publishing a ready runtime.",
                    ));
                }
            }
        }
        if started.elapsed() >= deadline {
            let code = discovery
                .code()
                .filter(|code| code != "RUNTIME_STOPPED")
                .unwrap_or_else(|| "SERVICE_READINESS_TIMEOUT".to_string());
            return Err(not_ready(
                &code,
                "The shared runtime did not become ready before the start deadline.",
            ));
        }
        if let Some(running_child) = child.as_mut() {
            match running_child.try_wait() {
                Ok(Some(_)) => {
                    child_exited = true;
                    child = None;
                }
                Ok(None) => {}
                Err(_) => {
                    child_exited = true;
                    child = None;
                }
            }
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Stop the verified runtime by identity, then wait until it is stopped.
pub fn stop_runtime(
    roots: &Roots,
    api_port: u16,
    expected_runtime_id: Option<&str>,
    deadline: Duration,
) -> Result<Value, CliError> {
    let discovery = discover(roots, api_port);
    let identity = match &discovery {
        Discovery::Stopped { .. } => {
            let mut payload = status_payload(&discovery);
            payload["requested"] = Value::Bool(false);
            return Ok(payload);
        }
        Discovery::Unverified { code } => {
            return Err(conflict(
                code,
                "The shared runtime identity could not be verified; no stop was requested.",
            ));
        }
        _ => discovery
            .identity()
            .cloned()
            .expect("verified discovery carries an identity"),
    };
    if let Some(expected) = expected_runtime_id {
        if expected != identity.runtime_id {
            return Err(conflict(
                "PROCESS_OWNERSHIP_CONFLICT",
                "The active runtime is not the requested runtime; no stop was requested.",
            ));
        }
    }
    match request_stop(roots, &identity) {
        Ok(()) => {}
        Err(StopFailure::IdentityChanged) => {
            return Err(conflict(
                "RUNTIME_IDENTITY_CHANGED",
                "The runtime identity changed before the stop request was published.",
            ));
        }
        Err(StopFailure::WriteFailed) => {
            return Err(CliError::new(
                EXIT_UNEXPECTED,
                "STOP_REQUEST_WRITE_FAILED",
                "The identity-bound stop request could not be written.",
            ));
        }
    }
    let started = Instant::now();
    let mut unverified_since: Option<Instant> = None;
    loop {
        match discover(roots, api_port) {
            Discovery::Stopped { .. } => {
                let mut payload = status_payload(&Discovery::Stopped {
                    stale_status: false,
                });
                payload["runtimeId"] = Value::String(identity.runtime_id.clone());
                payload["managerPid"] = Value::from(identity.manager_pid);
                payload["requested"] = Value::Bool(true);
                return Ok(payload);
            }
            Discovery::Unverified { code } => {
                let since = *unverified_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= STOP_UNVERIFIED_GRACE {
                    return Err(conflict(
                        &code,
                        "The runtime identity could not be verified while stopping.",
                    ));
                }
            }
            _ => {
                unverified_since = None;
            }
        }
        if started.elapsed() >= deadline {
            return Err(not_ready(
                "RUNTIME_STOP_TIMEOUT",
                "The runtime did not stop before the stop deadline.",
            )
            .with_guidance("Check 'projecta runtime status' and stop the runtime again if it is still running."));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Whether a ready outcome should be reported as spawned by this client.
fn effective_spawned(
    spawned: bool,
    child_pid: Option<u32>,
    child_running: bool,
    manager_pid: u32,
) -> bool {
    spawned && (child_running || child_pid == Some(manager_pid))
}

#[cfg(test)]
mod tests {
    use super::effective_spawned;

    #[test]
    fn only_the_winning_starter_reports_spawned() {
        // Packaged winner: bootloader child still running beside the worker
        // that published itself as manager (different PID).
        assert!(effective_spawned(true, Some(100), true, 200));
        // Source winner: the child process itself is the manager.
        assert!(effective_spawned(true, Some(200), true, 200));
        // Concurrent loser: its child exited, the manager is the peer's.
        assert!(!effective_spawned(true, Some(100), false, 200));
        // Attached without spawning anything.
        assert!(!effective_spawned(false, None, false, 200));
    }
}
