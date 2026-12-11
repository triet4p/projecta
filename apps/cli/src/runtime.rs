//! Shared local-runtime discovery, identity-bound stop, and explicit start.
//!
//! A runtime identity is trusted only when the per-user lock is held, the
//! published `runtime.json` binds this exact canonical data root (and package
//! root when one is resolved) at control protocol 1 and the expected package
//! version, the published manager PID is alive with the published creation
//! time (and the packaged image when the supervisor is a packaged exe), and—
//! for a ready runtime—the loopback API readiness document reports the same
//! runtime ID. No single signal (lock, PID, port, or health) is sufficient.
//! Discovery and status never start anything; only an explicit start spawns
//! the existing supervisor, detached, and two concurrent starts converge on
//! the one published tree.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Value};

use crate::http;
use crate::platform::{atomic_replace, lock_is_held, process_facts};
use crate::roots::{canonical, Roots, SupervisorKind};

pub const CONTROL_PROTOCOL: u32 = 1;
pub const STATUS_SCHEMA: &str = "projecta.runtime-status/1";
pub const DEFAULT_API_PORT: u16 = 18732;
const READINESS_TIMEOUT: Duration = Duration::from_secs(4);

const SERVICE_NAMES: [&str; 4] = ["postgres", "fuseki", "semanticCore", "api"];

/// Exact live identity of one supervisor tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub runtime_id: String,
    pub manager_pid: u32,
    pub manager_start_time: u64,
    pub state: String,
    pub package_version: String,
    pub url: Option<String>,
    pub services: BTreeMap<String, String>,
    pub failure_code: Option<String>,
    pub failure_service: Option<String>,
}

/// Verified condition of the runtime published for one data root.
#[derive(Debug, Clone)]
pub enum Discovery {
    Stopped {
        stale_status: bool,
    },
    Starting(Box<Identity>),
    Ready(Box<Identity>),
    Degraded {
        identity: Box<Identity>,
        code: String,
    },
    Failed {
        identity: Box<Identity>,
        code: String,
    },
    ShutdownFailed {
        identity: Box<Identity>,
        code: String,
    },
    Unverified {
        code: String,
    },
}

impl Discovery {
    #[must_use]
    pub fn state(&self) -> &'static str {
        match self {
            Self::Stopped { .. } => "stopped",
            Self::Starting(_) => "starting",
            Self::Ready(_) => "ready",
            Self::Degraded { .. } => "degraded",
            Self::Failed { .. } => "failed",
            Self::ShutdownFailed { .. } => "shutdown-failed",
            Self::Unverified { .. } => "unverified",
        }
    }

    #[must_use]
    pub fn identity(&self) -> Option<&Identity> {
        match self {
            Self::Stopped { .. } | Self::Unverified { .. } => None,
            Self::Starting(identity) | Self::Ready(identity) => Some(identity),
            Self::Degraded { identity, .. }
            | Self::Failed { identity, .. }
            | Self::ShutdownFailed { identity, .. } => Some(identity),
        }
    }

    #[must_use]
    pub fn verified(&self) -> bool {
        self.identity().is_some()
    }

    /// The finite diagnostic code for this view, when one applies.
    #[must_use]
    pub fn code(&self) -> Option<String> {
        match self {
            Self::Stopped { stale_status } => {
                if *stale_status {
                    Some("RUNTIME_STATUS_STALE".to_string())
                } else {
                    Some("RUNTIME_STOPPED".to_string())
                }
            }
            Self::Starting(_) => Some("RUNTIME_NOT_READY".to_string()),
            Self::Ready(_) => None,
            Self::Degraded { code, .. }
            | Self::Failed { code, .. }
            | Self::ShutdownFailed { code, .. }
            | Self::Unverified { code } => Some(code.clone()),
        }
    }
}

/// Sanitized machine-readable status payload for a definitive discovery.
#[must_use]
pub fn status_payload(discovery: &Discovery) -> Value {
    let identity = discovery.identity();
    let state = discovery.state();
    let code = if state == "stopped" {
        Some("RUNTIME_STOPPED".to_string())
    } else {
        discovery.code()
    };
    let mut payload = json!({
        "schema": STATUS_SCHEMA,
        "state": state,
        "verified": discovery.verified(),
        "code": code,
        "runtimeId": identity.map(|item| item.runtime_id.clone()),
        "managerPid": identity.map(|item| item.manager_pid),
        "packageVersion": identity.map(|item| item.package_version.clone()),
        "url": identity.and_then(|item| item.url.clone()),
        "services": identity.map_or_else(|| json!({}), |item| json!(item.services)),
        "failureCode": match discovery {
            Discovery::Failed { code, .. } | Discovery::ShutdownFailed { code, .. } => {
                Value::String(code.clone())
            }
            Discovery::Degraded { code, .. } => Value::String(code.clone()),
            _ => identity
                .and_then(|item| item.failure_code.clone())
                .map_or(Value::Null, Value::String),
        },
        "failureService": identity
            .and_then(|item| item.failure_service.clone())
            .map_or(Value::Null, Value::String),
        "staleStatus": matches!(discovery, Discovery::Stopped { stale_status: true }),
    });
    if let Some(guidance) = guidance_for(discovery) {
        payload["guidance"] = Value::String(guidance.to_string());
    }
    payload
}

fn guidance_for(discovery: &Discovery) -> Option<&'static str> {
    match discovery {
        Discovery::Stopped { .. } => {
            Some("Run 'projecta runtime start' to start the local runtime.")
        }
        Discovery::Starting(_) | Discovery::Degraded { .. } => {
            Some("The runtime is not ready yet; retry shortly or check 'projecta runtime status'.")
        }
        Discovery::Failed { .. } | Discovery::ShutdownFailed { .. } => Some(
            "Run 'projecta runtime stop', fix the reported failure, then 'projecta runtime start'.",
        ),
        _ => None,
    }
}

fn is_finite_code(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => return false,
    }
    value.len() <= 64 && chars.all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
}

fn status_path(data_root: &Path) -> PathBuf {
    data_root.join("state").join("runtime.json")
}

fn lock_path(data_root: &Path) -> PathBuf {
    data_root.join("state").join("runtime.lock")
}

fn stop_path(data_root: &Path) -> PathBuf {
    data_root.join("state").join("stop.json")
}

/// Read the raw published status document without trusting it.
fn read_document(data_root: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(status_path(data_root)).ok()?;
    let document: Value = serde_json::from_str(&text).ok()?;
    document.is_object().then_some(document)
}

fn parse_identity(
    document: Option<&Value>,
    data_root: &Path,
    expected_package_root: Option<&Path>,
) -> Result<Identity, String> {
    let Some(document) = document else {
        return Err("RUNTIME_STATUS_INVALID".to_string());
    };
    if document.get("controlProtocol").and_then(Value::as_u64) != Some(u64::from(CONTROL_PROTOCOL))
    {
        return Err("RUNTIME_PROTOCOL_INCOMPATIBLE".to_string());
    }
    let string = |key: &str| document.get(key).and_then(Value::as_str);
    let runtime_id = string("runtimeId").filter(|value| http::is_runtime_id(value));
    let manager_pid = document
        .get("managerPid")
        .and_then(Value::as_u64)
        .and_then(|pid| u32::try_from(pid).ok())
        .filter(|pid| *pid > 0);
    let manager_start_time = document
        .get("managerStartTime")
        .and_then(Value::as_u64)
        .filter(|time| *time > 0);
    let state = string("state").filter(|value| {
        matches!(
            *value,
            "starting" | "ready" | "stopped" | "failed" | "shutdown-failed"
        )
    });
    let package_version = string("packageVersion");
    let (
        Some(runtime_id),
        Some(manager_pid),
        Some(manager_start_time),
        Some(state),
        Some(package_version),
    ) = (
        runtime_id,
        manager_pid,
        manager_start_time,
        state,
        package_version,
    )
    else {
        return Err("RUNTIME_STATUS_INVALID".to_string());
    };
    if !same_root(string("dataRoot"), data_root) {
        return Err("RUNTIME_INSTANCE_MISMATCH".to_string());
    }
    if let Some(expected) = expected_package_root {
        if !same_root(string("packageRoot"), expected) {
            return Err("RUNTIME_INSTANCE_MISMATCH".to_string());
        }
    }
    if package_version != Roots::package_version() {
        return Err("RUNTIME_PROTOCOL_INCOMPATIBLE".to_string());
    }
    let mut services = BTreeMap::new();
    if let Some(raw) = document.get("services").and_then(Value::as_object) {
        for name in SERVICE_NAMES {
            if let Some(value) = raw.get(name).and_then(Value::as_str) {
                if matches!(value, "running" | "stopped") {
                    services.insert(name.to_string(), value.to_string());
                }
            }
        }
    }
    Ok(Identity {
        runtime_id: runtime_id.to_string(),
        manager_pid,
        manager_start_time,
        failure_code: string("failureCode")
            .filter(|code| is_finite_code(code))
            .map(str::to_string),
        failure_service: string("failedService")
            .filter(|service| SERVICE_NAMES.contains(service))
            .map(str::to_string),
        state: state.to_string(),
        package_version: package_version.to_string(),
        url: string("url")
            .filter(|url| url.starts_with("http://127.0.0.1:"))
            .map(str::to_string),
        services,
    })
}

fn same_root(published: Option<&str>, expected: &Path) -> bool {
    let (Some(published), Some(expected)) = (published, canonical(expected)) else {
        return false;
    };
    canonical(Path::new(published)).is_some_and(|actual| actual == expected)
}

/// Discover the runtime published for this exact data root. Never starts one.
#[must_use]
pub fn discover(roots: &Roots, api_port: u16) -> Discovery {
    let Some(data_root) = roots.data_root.as_deref() else {
        return Discovery::Unverified {
            code: "LOCAL_DATA_ROOT_MISSING".to_string(),
        };
    };
    match lock_is_held(&lock_path(data_root)) {
        None => {
            return Discovery::Unverified {
                code: "RUNTIME_LOCK_UNVERIFIED".to_string(),
            };
        }
        Some(false) => {
            return Discovery::Stopped {
                stale_status: read_document(data_root).is_some(),
            };
        }
        Some(true) => {}
    }
    let document = read_document(data_root);
    let identity = match parse_identity(document.as_ref(), data_root, roots.package_root.as_deref())
    {
        Ok(identity) => identity,
        Err(code) => return Discovery::Unverified { code },
    };
    let Some(facts) = process_facts(identity.manager_pid) else {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    };
    let image_ok =
        match &roots.supervisor {
            Some(SupervisorKind::Packaged(expected)) => facts.image.as_ref().is_some_and(|image| {
                match (canonical(image), canonical(expected)) {
                    (Some(actual), Some(expected_canonical)) => actual == expected_canonical,
                    _ => false,
                }
            }),
            _ => true,
        };
    if !facts.running || facts.start_time != Some(identity.manager_start_time) || !image_ok {
        return Discovery::Unverified {
            code: "RUNTIME_IDENTITY_UNVERIFIED".to_string(),
        };
    }
    match identity.state.as_str() {
        "starting" => Discovery::Starting(Box::new(identity)),
        "ready" => {
            let health = http::readiness_runtime_id(api_port, READINESS_TIMEOUT);
            if health.as_deref() != Some(identity.runtime_id.as_str()) {
                Discovery::Degraded {
                    code: "RUNTIME_READINESS_MISMATCH".to_string(),
                    identity: Box::new(identity),
                }
            } else {
                Discovery::Ready(Box::new(identity))
            }
        }
        "failed" => Discovery::Failed {
            code: identity
                .failure_code
                .clone()
                .unwrap_or_else(|| "RUNTIME_START_FAILED".to_string()),
            identity: Box::new(identity),
        },
        "shutdown-failed" => Discovery::ShutdownFailed {
            code: identity
                .failure_code
                .clone()
                .unwrap_or_else(|| "GRACEFUL_STOP_TIMEOUT".to_string()),
            identity: Box::new(identity),
        },
        _ => Discovery::Unverified {
            code: "RUNTIME_STATE_MISMATCH".to_string(),
        },
    }
}

fn status_matches(roots: &Roots, identity: &Identity) -> bool {
    let Some(data_root) = roots.data_root.as_deref() else {
        return false;
    };
    let Ok(current) = parse_identity(
        read_document(data_root).as_ref(),
        data_root,
        roots.package_root.as_deref(),
    ) else {
        return false;
    };
    matches!(
        current.state.as_str(),
        "starting" | "ready" | "failed" | "shutdown-failed"
    ) && current.runtime_id == identity.runtime_id
        && current.manager_pid == identity.manager_pid
        && current.manager_start_time == identity.manager_start_time
}

/// Why an identity-bound stop request was refused or failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopFailure {
    IdentityChanged,
    WriteFailed,
}

/// Atomically publish one identity-bound `stop.json` request. The manager
/// consumes it only when its own runtime ID and manager PID match.
pub fn request_stop(roots: &Roots, identity: &Identity) -> Result<(), StopFailure> {
    let Some(data_root) = roots.data_root.as_deref() else {
        return Err(StopFailure::WriteFailed);
    };
    if !status_matches(roots, identity) {
        return Err(StopFailure::IdentityChanged);
    }
    let state_dir = data_root.join("state");
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = state_dir.join(format!("stop.json.{}.{}.tmp", identity.manager_pid, nonce));
    let content = json!({
        "controlProtocol": CONTROL_PROTOCOL,
        "runtimeId": identity.runtime_id,
        "managerPid": identity.manager_pid,
    })
    .to_string();
    let write_result = (|| -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        use std::io::Write as _;
        file.write_all(content.as_bytes())?;
        file.sync_all()
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::WriteFailed);
    }
    if !status_matches(roots, identity) {
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::IdentityChanged);
    }
    if atomic_replace(&temporary, &stop_path(data_root)).is_err() {
        let _ = std::fs::remove_file(&temporary);
        return Err(StopFailure::WriteFailed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{is_finite_code, parse_identity, status_payload, Discovery, Identity};
    use serde_json::json;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn identity() -> Identity {
        Identity {
            runtime_id: "0123456789abcdef0123456789abcdef".to_string(),
            manager_pid: 4242,
            manager_start_time: 12345,
            state: "ready".to_string(),
            package_version: "1.0.1".to_string(),
            url: Some("http://127.0.0.1:18732/".to_string()),
            services: BTreeMap::from([("api".to_string(), "running".to_string())]),
            failure_code: None,
            failure_service: None,
        }
    }

    #[test]
    fn finite_codes_are_strict() {
        assert!(is_finite_code("RUNTIME_STOPPED"));
        assert!(is_finite_code("A1"));
        assert!(!is_finite_code("runtime_stopped"));
        assert!(!is_finite_code("1START"));
        assert!(!is_finite_code(""));
    }

    #[test]
    fn stopped_payload_reports_guidance_and_no_identity() {
        let payload = status_payload(&Discovery::Stopped { stale_status: true });
        assert_eq!(payload["state"], "stopped");
        assert_eq!(payload["code"], "RUNTIME_STOPPED");
        assert_eq!(payload["staleStatus"], true);
        assert_eq!(payload["runtimeId"], serde_json::Value::Null);
        assert!(payload["guidance"]
            .as_str()
            .is_some_and(|text| text.contains("runtime start")));
    }

    #[test]
    fn ready_payload_carries_the_verified_identity() {
        let payload = status_payload(&Discovery::Ready(Box::new(identity())));
        assert_eq!(payload["state"], "ready");
        assert_eq!(payload["verified"], true);
        assert_eq!(payload["runtimeId"], "0123456789abcdef0123456789abcdef");
        assert_eq!(payload["managerPid"], 4242);
        assert!(payload.get("guidance").is_none());
    }

    #[test]
    fn identity_parsing_refuses_mismatched_roots_and_versions() {
        let root = PathBuf::from(".");
        let canonical_root = crate::roots::canonical(&root).expect("temp canonicalizes");
        let document = json!({
            "controlProtocol": 1,
            "runtimeId": "0123456789abcdef0123456789abcdef",
            "managerPid": 9,
            "managerStartTime": 77,
            "state": "ready",
            "packageVersion": "1.0.1",
            "dataRoot": canonical_root,
            "packageRoot": canonical_root,
            "services": {"api": "running", "bogus": "running"},
        });
        let parsed = parse_identity(Some(&document), &root, Some(&root)).expect("identity parses");
        assert_eq!(parsed.services.len(), 1, "unknown services are dropped");

        let wrong_root = json!({
            "controlProtocol": 1,
            "runtimeId": "0123456789abcdef0123456789abcdef",
            "managerPid": 9,
            "managerStartTime": 77,
            "state": "ready",
            "packageVersion": "1.0.1",
            "dataRoot": "C:/definitely/not/the/data/root",
            "packageRoot": canonical_root,
        });
        assert_eq!(
            parse_identity(Some(&wrong_root), &root, Some(&root)),
            Err("RUNTIME_INSTANCE_MISMATCH".to_string())
        );

        let wrong_version = json!({
            "controlProtocol": 1,
            "runtimeId": "0123456789abcdef0123456789abcdef",
            "managerPid": 9,
            "managerStartTime": 77,
            "state": "ready",
            "packageVersion": "9.9.9",
            "dataRoot": canonical_root,
            "packageRoot": canonical_root,
        });
        assert_eq!(
            parse_identity(Some(&wrong_version), &root, Some(&root)),
            Err("RUNTIME_PROTOCOL_INCOMPATIBLE".to_string())
        );
    }
}
