/// End-to-end fixture tests: a published-but-fake supervisor identity (this
/// test process holds the lock and lends its PID/start time) in front of a
/// fake loopback API that enforces the scoped-intent contract exactly like
/// the server does. These prove the client wiring for discovery, scoping,
/// stale refusal, and isolation without a real service tree.
use super::{execute, Config};
use crate::platform;
use crate::roots::{canonical, Roots};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub(crate) const RUNTIME_ID: &str = "0123456789abcdef0123456789abcdef";
const OTHER_RUNTIME_ID: &str = "fedcba9876543210fedcba9876543210";
pub(crate) const REVISION: &str = "catalog-r-0123456789abcdef0123456789";
pub(crate) const HANDLE_A: &str = "handle-project-a-0001";
pub(crate) const HANDLE_B: &str = "handle-project-b-0002";
pub(crate) const HANDLE_C: &str = "handle-project-c-0003";

#[derive(Clone)]
struct FakeState {
    empty: bool,
    health_runtime_id: String,
    notes: Arc<Mutex<crate::note_fake_api::NoteStore>>,
    connectors: Arc<Mutex<crate::connector_fake_api::ConnectorStore>>,
    reviews: Arc<Mutex<crate::review_fake_api::ReviewStore>>,
    transfers: Arc<Mutex<crate::transfer_fake_api::TransferStore>>,
}

pub(crate) struct FakeApi {
    port: u16,
    state: FakeState,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

fn catalog_item(handle: &str) -> Value {
    let name = match handle {
        HANDLE_A => "Dự án A",
        HANDLE_C => "Empty C",
        _ => "Fixture B",
    };
    json!({
        "handle": handle,
        "name": name,
        "summary": null,
        "status": "active",
        "counts": {"requirements": 1, "tasks": 2, "questions": 0, "risks": 0, "notes": 3, "candidates": 0},
        "lastActivityAt": null,
        "health": "fresh",
        "freshness": {"state": "current", "revision": "fresh-r-1"},
    })
}

pub(crate) fn problem(status: u16, code: &str, title: &str, detail: &str) -> (u16, Value) {
    (
        status,
        json!({
            "type": format!("https://w3id.org/projecta/problems/{}", code.to_ascii_lowercase()),
            "title": title,
            "status": status,
            "code": code,
            "detail": detail,
            "requestId": "req-problem",
        }),
    )
}

fn route(
    state: &FakeState,
    method: &str,
    raw_path: &str,
    headers: &std::collections::HashMap<String, String>,
    body: &Value,
) -> (u16, Value) {
    let path = raw_path.split('?').next().unwrap_or(raw_path);
    if let Some(result) = crate::graph_fake_api::fake_graph_route(method, raw_path, headers, body) {
        return result;
    }
    if let Some(result) =
        crate::note_fake_api::fake_notes_route(&state.notes, method, path, headers, body)
    {
        return result;
    }
    if let Some(result) =
        crate::review_fake_api::fake_review_route(&state.reviews, method, path, headers, body)
    {
        return result;
    }
    if let Some(result) = crate::connector_fake_api::fake_connector_route(
        &state.connectors,
        method,
        raw_path,
        headers,
        body,
    ) {
        return result;
    }
    if method != "GET" {
        return problem(
            405,
            "METHOD_NOT_ALLOWED",
            "Method not allowed",
            "Only GET is faked.",
        );
    }
    if path == "/health/ready" {
        return (
            200,
            json!({"status": "ready", "semanticCore": "ready", "runtimeId": state.health_runtime_id}),
        );
    }
    if path == "/v1/projects" {
        let projects = if state.empty {
            Vec::new()
        } else {
            vec![
                catalog_item(HANDLE_A),
                catalog_item(HANDLE_B),
                catalog_item(HANDLE_C),
            ]
        };
        return (
            200,
            json!({"requestId": "req-catalog", "catalogRevision": REVISION, "projects": projects, "nextCursor": null}),
        );
    }
    if let Some(rest) = path.strip_prefix("/v1/projects/") {
        let (handle, overview) = match rest.split_once('/') {
            Some((handle, "overview")) => (handle, true),
            Some(_) => {
                return problem(
                    404,
                    "PROJECT_NOT_FOUND",
                    "Project not found",
                    "No such project.",
                )
            }
            None => (rest, false),
        };
        let scoped_handle = headers.get("x-projecta-scoped-handle").map(String::as_str);
        let scoped_revision = headers
            .get("x-projecta-scoped-catalog-revision")
            .map(String::as_str);
        if scoped_handle != Some(handle) || scoped_revision != Some(REVISION) {
            return problem(
                409,
                "PROJECT_SCOPE_STALE",
                "Project scope is not current",
                "Refresh the project catalog and retry with a current project scope.",
            );
        }
        if handle != HANDLE_A && handle != HANDLE_B && handle != HANDLE_C {
            return problem(
                404,
                "PROJECT_NOT_FOUND",
                "Project not found",
                "No such project.",
            );
        }
        let mut item = catalog_item(handle);
        if overview {
            let object = item.as_object_mut().expect("item object");
            object.insert(
                "requestId".to_string(),
                Value::String("req-overview".to_string()),
            );
            object.insert(
                "currentRequirements".to_string(),
                json!([{"id": "req-1", "title": "Yêu cầu một"}]),
            );
            object.insert("openQuestions".to_string(), json!([]));
            object.insert("tasks".to_string(), json!([]));
            object.insert("blockers".to_string(), json!([]));
            object.insert("risks".to_string(), json!([]));
            object.insert(
                "recentNotes".to_string(),
                json!([{"id": "note-1", "text": "Ghi chú tiếng Việt"}]),
            );
            object.insert("pendingCandidates".to_string(), json!([]));
            object.insert("evidenceCoverage".to_string(), json!({"requirements": 1}));
            object.insert("portableExportEnabled".to_string(), Value::Bool(false));
            return (200, item);
        }
        return (200, json!({"requestId": "req-show", "project": item}));
    }
    problem(
        404,
        "RESOURCE_NOT_FOUND",
        "Not found",
        "Unknown fake route.",
    )
}

impl FakeApi {
    fn start(state: FakeState) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("fake api binds");
        listener
            .set_nonblocking(true)
            .expect("nonblocking listener");
        let port = listener.local_addr().expect("fake api addr").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let sequence = Arc::new(AtomicUsize::new(0));
        let retained_state = state.clone();
        let thread = {
            let requests = Arc::clone(&requests);
            let stop = Arc::clone(&stop);
            let sequence = Arc::clone(&sequence);
            std::thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    let mut stream = match listener.accept() {
                        Ok((stream, _)) => stream,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(10));
                            continue;
                        }
                        Err(_) => break,
                    };
                    // The accepted stream inherits the listener's nonblocking
                    // mode on Windows; restore blocking so the read below
                    // waits for the request instead of racing it.
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut raw = Vec::new();
                    let mut chunk = [0_u8; 4096];
                    let read_started = std::time::Instant::now();
                    loop {
                        match stream.read(&mut chunk) {
                            Ok(0) => break,
                            Ok(count) => {
                                raw.extend_from_slice(&chunk[..count]);
                                if let Some(head_end) =
                                    raw.windows(4).position(|w| w == b"\r\n\r\n")
                                {
                                    let head =
                                        String::from_utf8_lossy(&raw[..head_end]).into_owned();
                                    let length: usize = head
                                        .lines()
                                        .filter_map(|line| line.split_once(':'))
                                        .find(|(name, _)| {
                                            name.trim().eq_ignore_ascii_case("content-length")
                                        })
                                        .and_then(|(_, value)| value.trim().parse().ok())
                                        .unwrap_or(0);
                                    if raw.len() >= head_end + 4 + length {
                                        break;
                                    }
                                }
                            }
                            // WouldBlock (timeout) must never be answered as
                            // an empty request: wait/retry until the bounded
                            // read deadline, then give up on this connection.
                            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                if read_started.elapsed() < Duration::from_secs(5) {
                                    continue;
                                }
                                break;
                            }
                            Err(_) => break,
                        }
                    }
                    let text = String::from_utf8_lossy(&raw).into_owned();
                    let mut lines = text.lines();
                    let request_line = lines.next().unwrap_or_default().to_string();
                    let mut headers = std::collections::HashMap::new();
                    for line in lines {
                        if let Some((name, value)) = line.split_once(':') {
                            headers
                                .insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
                        }
                    }
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or_default().to_string();
                    let path = parts.next().unwrap_or_default().to_string();
                    let request_body: Value = text
                        .split_once("\r\n\r\n")
                        .and_then(|(_, raw_body)| serde_json::from_str(raw_body).ok())
                        .unwrap_or(Value::Null);
                    let head_end = raw
                        .windows(4)
                        .position(|w| w == b"\r\n\r\n")
                        .unwrap_or(raw.len());
                    let body_len: usize = headers
                        .get("content-length")
                        .and_then(|value| value.trim().parse().ok())
                        .unwrap_or(0);
                    let body_start = (head_end + 4).min(raw.len());
                    let body_bytes =
                        raw[body_start..(body_start + body_len).min(raw.len())].to_vec();
                    let record = format!(
                        "{method} {path} scoped-handle={} scoped-revision={} idem={} ifmatch={}",
                        headers
                            .get("x-projecta-scoped-handle")
                            .map_or("-", String::as_str),
                        headers
                            .get("x-projecta-scoped-catalog-revision")
                            .map_or("-", String::as_str),
                        headers.get("idempotency-key").map_or("-", String::as_str),
                        headers.get("if-match").map_or("-", String::as_str),
                    );
                    requests.lock().expect("records lock").push(record);
                    let number = sequence.fetch_add(1, Ordering::SeqCst);
                    let status_text = |status: u16| match status {
                        200 => "OK",
                        201 => "Created",
                        400 => "Bad Request",
                        404 => "Not Found",
                        405 => "Method Not Allowed",
                        409 => "Conflict",
                        422 => "Unprocessable Entity",
                        503 => "Service Unavailable",
                        _ => "Error",
                    };
                    if let Some((status, content_type, extra, payload)) =
                        crate::transfer_fake_api::fake_transfer_route(
                            &state.transfers,
                            &method,
                            &path,
                            &headers,
                            &body_bytes,
                            &request_body,
                        )
                    {
                        let mut response = format!(
                            "HTTP/1.1 {status} {}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n",
                            status_text(status),
                            payload.len(),
                        )
                        .into_bytes();
                        for (name, value) in &extra {
                            response.extend(format!("{name}: {value}\r\n").into_bytes());
                        }
                        response.extend(
                            format!("X-Operation-Id: op-{number}\r\nConnection: close\r\n\r\n")
                                .into_bytes(),
                        );
                        response.extend_from_slice(&payload);
                        let _ = stream.write_all(&response);
                        continue;
                    }
                    let (status, body) = route(&state, &method, &path, &headers, &request_body);
                    let body_text = body.to_string();
                    let response = format!(
                            "HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Request-Id: req-{number}\r\nX-Operation-Id: op-{number}\r\nConnection: close\r\n\r\n{body_text}",
                            status_text(status),
                            body_text.len(),
                        );
                    let _ = stream.write_all(response.as_bytes());
                }
            })
        };
        Self {
            port,
            requests,
            stop,
            state: retained_state,
            thread: Some(thread),
        }
    }

    pub(crate) fn records(&self) -> Vec<String> {
        self.requests.lock().expect("records lock").clone()
    }

    pub(crate) fn port(&self) -> u16 {
        self.port
    }

    pub(crate) fn transfer_store(&self) -> Arc<Mutex<crate::transfer_fake_api::TransferStore>> {
        Arc::clone(&self.state.transfers)
    }

    /// Simulate a runtime restart: a fresh listener over the same stores.
    pub(crate) fn restart(&mut self) {
        let state = self.state.clone();
        self.shutdown();
        let mut fresh = std::mem::ManuallyDrop::new(Self::start(state));
        self.port = fresh.port;
        self.requests = std::mem::replace(&mut fresh.requests, Arc::new(Mutex::new(Vec::new())));
        self.stop = std::mem::replace(&mut fresh.stop, Arc::new(AtomicBool::new(false)));
        self.thread = fresh.thread.take();
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for FakeApi {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) struct Fixture {
    pub(crate) config: Config,
    pub(crate) api: FakeApi,
    _lock: std::fs::File,
}

pub(crate) fn ready_fixture(
    label: &str,
    empty: bool,
    health_id: &str,
    package_mismatch: bool,
) -> Fixture {
    let unique = format!(
        "projecta-cli-fake-{}-{label}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    );
    let root = std::env::temp_dir().join(unique);
    let data_root = root.join("data");
    let package_root = root.join("package");
    let other_package = root.join("other-package");
    std::fs::create_dir_all(data_root.join("state")).expect("data root");
    std::fs::create_dir_all(&package_root).expect("package root");
    std::fs::create_dir_all(&other_package).expect("other package");
    let lock = platform::hold_lock(&data_root.join("state").join("runtime.lock"));
    let start_time = platform::process_facts(std::process::id())
        .and_then(|facts| facts.start_time)
        .expect("own process start time");
    let published_package = if package_mismatch {
        &other_package
    } else {
        &package_root
    };
    let document = json!({
        "controlProtocol": 1,
        "runtimeId": RUNTIME_ID,
        "managerPid": std::process::id(),
        "managerStartTime": start_time,
        "state": "ready",
        "packageVersion": env!("CARGO_PKG_VERSION"),
        "dataRoot": canonical(&data_root).expect("data canonical"),
        "packageRoot": canonical(published_package).expect("package canonical"),
        "url": "http://127.0.0.1:18732/",
        "services": {"api": "running"},
    });
    std::fs::write(
        data_root.join("state").join("runtime.json"),
        document.to_string(),
    )
    .expect("runtime document");
    let api = FakeApi::start(FakeState {
        empty,
        health_runtime_id: health_id.to_string(),
        notes: Arc::new(Mutex::new(crate::note_fake_api::NoteStore::default())),
        connectors: Arc::new(Mutex::new(
            crate::connector_fake_api::ConnectorStore::default(),
        )),
        reviews: Arc::new(Mutex::new(crate::review_fake_api::ReviewStore::default())),
        transfers: Arc::new(Mutex::new(
            crate::transfer_fake_api::TransferStore::default(),
        )),
    });
    let config = Config {
        roots: Roots::from_parts(Some(data_root), Some(package_root), None),
        api_port: api.port,
        start_deadline: Duration::from_secs(5),
        stop_deadline: Duration::from_secs(5),
    };
    Fixture {
        config,
        api,
        _lock: lock,
    }
}

pub(crate) fn tokens(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(OsString::from).collect()
}

pub(crate) fn document(result: &super::ExecResult) -> Value {
    serde_json::from_str(result.stdout.trim()).expect("single JSON document on stdout")
}

#[test]
fn project_discovery_is_scoped_and_isolated_between_projects() {
    let fixture = ready_fixture("scoped", false, RUNTIME_ID, false);

    let list = execute(&tokens(&["project", "list", "--json"]), &fixture.config);
    assert_eq!(list.exit_code, 0, "stdout: {}", list.stdout);
    let body = document(&list);
    assert_eq!(
        body["result"]["projects"]
            .as_array()
            .expect("projects")
            .len(),
        3
    );
    assert_eq!(body["result"]["catalogRevision"], REVISION);
    assert!(body["requestId"]
        .as_str()
        .is_some_and(|v| v.starts_with("req-")));
    assert!(list.stderr.is_empty());

    let text = execute(&tokens(&["project", "list"]), &fixture.config);
    assert_eq!(text.exit_code, 0);
    assert!(
        text.stdout.contains("Dự án A"),
        "unicode names render: {}",
        text.stdout
    );
    assert!(text.stderr.is_empty());

    let show_a = execute(
        &tokens(&["project", "show", "--project", HANDLE_A, "--json"]),
        &fixture.config,
    );
    assert_eq!(show_a.exit_code, 0, "stdout: {}", show_a.stdout);
    assert_eq!(document(&show_a)["result"]["project"]["name"], "Dự án A");

    let overview_b = execute(
        &tokens(&["project", "overview", "--project", HANDLE_B, "--json"]),
        &fixture.config,
    );
    assert_eq!(overview_b.exit_code, 0, "stdout: {}", overview_b.stdout);
    let body = document(&overview_b);
    assert_eq!(body["result"]["handle"], HANDLE_B);
    assert_eq!(body["result"]["name"], "Fixture B");

    let records = fixture.api.records();
    assert!(
        records.iter().all(|r| !r.starts_with("POST")),
        "selection must never be mutated: {records:?}"
    );
    let scoped: Vec<&String> = records
        .iter()
        .filter(|r| r.contains(HANDLE_B) || r.contains(HANDLE_A))
        .collect();
    assert!(!scoped.is_empty());
    assert!(scoped
        .iter()
        .all(|r| r.contains(&format!("scoped-revision={REVISION}"))));
}

#[test]
fn stale_catalog_revision_is_exit_6_with_correlation() {
    let fixture = ready_fixture("stale", false, RUNTIME_ID, false);
    let result = execute(
        &tokens(&[
            "project",
            "show",
            "--project",
            HANDLE_A,
            "--catalog-revision",
            "catalog-r-stale0000000000000000000",
            "--json",
        ]),
        &fixture.config,
    );
    assert_eq!(result.exit_code, 6, "stdout: {}", result.stdout);
    let body = document(&result);
    assert_eq!(body["error"]["code"], "PROJECT_SCOPE_STALE");
    assert_eq!(body["error"]["status"], 409);
    assert!(body["requestId"]
        .as_str()
        .is_some_and(|v| v.starts_with("req-")));
    assert!(result.stderr.is_empty());
}

#[test]
fn unknown_handle_with_auto_resolution_is_exit_7_without_a_scoped_call() {
    let fixture = ready_fixture("unknown", false, RUNTIME_ID, false);
    let result = execute(
        &tokens(&[
            "project",
            "show",
            "--project",
            "handle-project-z-9999",
            "--json",
        ]),
        &fixture.config,
    );
    assert_eq!(result.exit_code, 7, "stdout: {}", result.stdout);
    assert_eq!(document(&result)["error"]["code"], "PROJECT_NOT_FOUND");
    let records = fixture.api.records();
    assert!(
        records
            .iter()
            .all(|r| !r.contains("/handle-project-z-9999")),
        "an unknown handle must not reach the scoped routes: {records:?}"
    );
}

#[test]
fn empty_catalog_is_healthy_empty_not_unavailable() {
    let fixture = ready_fixture("empty", true, RUNTIME_ID, false);
    let result = execute(&tokens(&["project", "list", "--json"]), &fixture.config);
    assert_eq!(result.exit_code, 0, "stdout: {}", result.stdout);
    let body = document(&result);
    assert_eq!(
        body["result"]["projects"]
            .as_array()
            .expect("projects")
            .len(),
        0
    );
    let text = execute(&tokens(&["project", "list"]), &fixture.config);
    assert!(text.stdout.contains("No projects in the catalog."));
}

#[test]
fn readiness_mismatch_degrades_status_and_business_commands() {
    let fixture = ready_fixture("degraded", false, OTHER_RUNTIME_ID, false);
    let status = execute(&tokens(&["runtime", "status", "--json"]), &fixture.config);
    assert_eq!(status.exit_code, 0, "stdout: {}", status.stdout);
    let body = document(&status);
    assert_eq!(body["result"]["state"], "degraded");
    assert_eq!(body["result"]["code"], "RUNTIME_READINESS_MISMATCH");
    assert_eq!(body["result"]["verified"], true);

    let list = execute(&tokens(&["project", "list", "--json"]), &fixture.config);
    assert_eq!(list.exit_code, 3, "stdout: {}", list.stdout);
    assert_eq!(
        document(&list)["error"]["code"],
        "RUNTIME_READINESS_MISMATCH"
    );
}

#[test]
fn mismatched_package_root_is_an_identity_conflict() {
    let fixture = ready_fixture("mismatch", false, RUNTIME_ID, true);
    let status = execute(&tokens(&["runtime", "status", "--json"]), &fixture.config);
    assert_eq!(status.exit_code, 4, "stdout: {}", status.stdout);
    assert_eq!(
        document(&status)["error"]["code"],
        "RUNTIME_INSTANCE_MISMATCH"
    );
    assert!(status.stderr.is_empty());
}
