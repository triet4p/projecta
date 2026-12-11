//! Fake connector routes for the fixture runtime: a catalog, seeded
//! installations in two projects (one enabled, one disabled), and a
//! mutable store so create/update/enable/disable/sync/retry lifecycles
//! are observable end to end. The shapes mirror the server projections
//! (opaque handles, finite safe state, no fixture reference or setup
//! handle ever projected back), including its scoped-intent refusal and
//! its finite problem codes.
//!
//! Deterministic triggers: a fixture reference containing `forbidden`
//! refuses creation (403), `fixture://slow` runs report `running` for
//! one read before succeeding (the client must poll), and
//! `fixture://failed` runs terminate failed.
use crate::fake_runtime_tests::{problem, HANDLE_A, HANDLE_B, REVISION};
use serde_json::{json, Value};
use std::collections::HashMap;

const AS_OF: &str = "2026-08-10T00:00:00Z";

#[derive(Clone)]
struct Run {
    handle: String,
    state: String,
    event_count: u64,
    replay_count: u64,
    failure_code: Option<String>,
    revision: u64,
    reads: u64,
}

#[derive(Clone)]
struct Installation {
    handle: String,
    connector_type: String,
    capabilities: Vec<String>,
    enabled: bool,
    revision: u64,
    fixture_reference: String,
    secret_configured: bool,
    runs: Vec<Run>,
    sync_keys: HashMap<String, String>,
}

#[derive(Clone)]
pub(crate) struct ConnectorStore {
    projects: HashMap<String, Vec<Installation>>,
    sequence: u64,
}

impl Default for ConnectorStore {
    fn default() -> Self {
        let mut alpha = seeded("ci-seed-alpha", "fixture://alpha", true, 1);
        alpha.runs.push(Run {
            handle: "cr-seed-alpha".to_string(),
            state: "succeeded".to_string(),
            event_count: 2,
            replay_count: 0,
            failure_code: None,
            revision: 1,
            reads: 0,
        });
        let bravo = seeded("ci-seed-bravo", "fixture://bravo", false, 3);
        let mut projects = HashMap::new();
        projects.insert(HANDLE_A.to_string(), vec![alpha]);
        projects.insert(HANDLE_B.to_string(), vec![bravo]);
        projects.insert("handle-project-c-0003".to_string(), Vec::new());
        Self {
            projects,
            sequence: 0,
        }
    }
}

fn seeded(handle: &str, fixture: &str, enabled: bool, revision: u64) -> Installation {
    Installation {
        handle: handle.to_string(),
        connector_type: "json-mock".to_string(),
        capabilities: vec!["inbound-import".to_string()],
        enabled,
        revision,
        fixture_reference: fixture.to_string(),
        secret_configured: false,
        runs: Vec::new(),
        sync_keys: HashMap::new(),
    }
}

impl ConnectorStore {
    fn next_handle(&mut self, prefix: &str) -> String {
        self.sequence += 1;
        format!("{prefix}-{:04}", self.sequence)
    }
}

fn not_found() -> (u16, Value) {
    problem(
        404,
        "CONNECTOR_NOT_FOUND",
        "Connector not found",
        "No such connector installation or run in this project.",
    )
}

fn conflict(code: &str, detail: &str) -> (u16, Value) {
    problem(409, code, "Connector conflict", detail)
}

fn invalid(detail: &str) -> (u16, Value) {
    problem(
        400,
        "CONNECTOR_INVALID",
        "Invalid connector request",
        detail,
    )
}

fn forbidden() -> (u16, Value) {
    problem(
        403,
        "CONNECTOR_FORBIDDEN",
        "Connector forbidden",
        "This actor may not perform that connector action.",
    )
}

fn scoped_problem(headers: &HashMap<String, String>, path_handle: &str) -> Option<(u16, Value)> {
    let handle = headers.get("x-projecta-scoped-handle").map(String::as_str);
    let revision = headers
        .get("x-projecta-scoped-catalog-revision")
        .map(String::as_str);
    if handle == Some(path_handle) && revision == Some(REVISION) {
        return None;
    }
    Some(problem(
        409,
        "PROJECT_SCOPE_STALE",
        "Project scope is not current",
        "Refresh the project catalog and retry with a current project scope.",
    ))
}

fn query_int(raw_path: &str, key: &str, default: u64) -> u64 {
    raw_path
        .split('?')
        .nth(1)
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .and_then(|(_, value)| value.parse::<u64>().ok())
        .unwrap_or(default)
}

fn body_u64(body: &Value, key: &str) -> Option<u64> {
    match body.get(key) {
        Some(Value::Number(number)) => number.as_u64(),
        Some(Value::String(text)) => text.parse::<u64>().ok(),
        _ => None,
    }
}

fn body_string(body: &Value, key: &str) -> Option<String> {
    match body.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

fn catalog() -> (u16, Value) {
    let item = |connector_type: &str, setup_mode: &str, guidance: &str| {
        json!({
            "connectorType": connector_type,
            "contractVersion": "1.0",
            "displayName": connector_type,
            "capabilities": ["inbound-import"],
            "limits": {"maxEvents": 100, "maxRepositories": 1},
            "setupMode": setup_mode,
            "consentGuidance": guidance,
        })
    };
    (
        200,
        json!({
            "requestId": "req-catalog",
            "items": [
                item("json-mock", "fixture", "Uses a server-approved replay fixture; no provider credential is entered here."),
                item("teams", "operator-setup", "Requires one operator-controlled tenant/team/channel setup and ChannelMessage.Read.Group resource-specific consent."),
                item("github-public-issues", "operator-setup", "Binds one exact public GitHub repository through a short-lived operator setup handle; no token or provider URL is entered here."),
            ]
        }),
    )
}

fn installation_json(inst: &Installation) -> Value {
    let setup_status = if inst.secret_configured
        || inst.connector_type == "json-mock"
        || inst.connector_type == "github-public-issues"
    {
        "ready"
    } else {
        "setup-required"
    };
    let guidance = match inst.connector_type.as_str() {
        "teams" => "Teams uses operator-controlled tenant/team/channel setup and approved resource-specific consent.",
        "github-public-issues" => "GitHub Public Issues binds one exact public repository through an operator setup handle; no token is stored.",
        _ => "Server-approved fixture connector.",
    };
    json!({
        "requestId": "req-connector",
        "handle": inst.handle,
        "connectorType": inst.connector_type,
        "capabilities": inst.capabilities,
        "enabled": inst.enabled,
        "revision": inst.revision,
        "secretConfigured": inst.secret_configured,
        "fixtureConfigured": inst.connector_type == "json-mock",
        "setupStatus": setup_status,
        "consentGuidance": guidance,
    })
}

fn run_json(run: &Run) -> Value {
    let terminal = !matches!(run.state.as_str(), "running" | "in_progress");
    json!({
        "requestId": "req-connector",
        "handle": run.handle,
        "state": run.state,
        "eventCount": run.event_count,
        "replayCount": run.replay_count,
        "failureCode": run.failure_code,
        "deadLetterAvailable": false,
        "revision": run.revision,
        "startedAt": AS_OF,
        "terminalAt": if terminal { Value::String(AS_OF.to_string()) } else { Value::Null },
        "cursorBeforeDigest": Value::Null,
        "cursorAfterDigest": Value::Null,
    })
}

fn find_inst_mut<'a>(
    store: &'a mut ConnectorStore,
    project: &str,
    handle: &str,
) -> Option<&'a mut Installation> {
    store
        .projects
        .get_mut(project)?
        .iter_mut()
        .find(|inst| inst.handle == handle)
}

fn find_inst<'a>(
    store: &'a ConnectorStore,
    project: &str,
    handle: &str,
) -> Option<&'a Installation> {
    store
        .projects
        .get(project)?
        .iter()
        .find(|inst| inst.handle == handle)
}

fn new_run(inst: &Installation, prefix: &str) -> Run {
    let handle = format!("{prefix}-{:04}", inst.runs.len() + 1);
    let (state, events, failure) = match inst.fixture_reference.as_str() {
        "fixture://failed" => ("failed", 0, Some("ADAPTER_FAILED".to_string())),
        "fixture://slow" => ("running", 3, None),
        "fixture://never" => ("running", 0, None),
        _ => ("succeeded", 1, None),
    };
    Run {
        handle,
        state: state.to_string(),
        event_count: events,
        replay_count: 0,
        failure_code: failure,
        revision: 1,
        reads: 0,
    }
}

fn settle_slow(inst: &mut Installation, run_handle: &str) {
    // The never-settles fixture stays running so the client's bounded
    // poll budget is exercised to exhaustion.
    if inst.fixture_reference == "fixture://never" {
        return;
    }
    if let Some(run) = inst.runs.iter_mut().find(|run| run.handle == run_handle) {
        if run.state == "running" {
            run.reads += 1;
            if run.reads >= 2 {
                run.state = "succeeded".to_string();
            }
        }
    }
}

pub(crate) fn fake_connector_route(
    store: &std::sync::Mutex<ConnectorStore>,
    method: &str,
    raw_path: &str,
    headers: &HashMap<String, String>,
    body: &Value,
) -> Option<(u16, Value)> {
    let path = raw_path.split('?').next().unwrap_or(raw_path);
    if path == "/v1/connectors/catalog" {
        if method != "GET" {
            return Some(problem(
                405,
                "METHOD_NOT_ALLOWED",
                "Method not allowed",
                "Only GET is faked.",
            ));
        }
        return Some(catalog());
    }
    let rest = path.strip_prefix("/v1/projects/")?;
    let segments: Vec<&str> = rest.split('/').collect();
    if segments.get(1) != Some(&"connectors") || segments.get(2) != Some(&"installations") {
        return None;
    }
    let project = segments[0].to_string();
    if let Some(problem) = scoped_problem(headers, &project) {
        return Some(problem);
    }
    let mut store = store.lock().expect("connector store lock");
    match segments.as_slice() {
        [_, _, _] => match method {
            "GET" => {
                let limit = query_int(raw_path, "limit", 50) as usize;
                let offset = query_int(raw_path, "offset", 0) as usize;
                let installations = store.projects.get(&project).cloned().unwrap_or_default();
                let page: Vec<Value> = installations
                    .iter()
                    .skip(offset)
                    .take(limit)
                    .map(installation_json)
                    .collect();
                let next_offset = if page.len() == limit {
                    Value::from(offset + page.len())
                } else {
                    Value::Null
                };
                Some((
                    200,
                    json!({
                        "requestId": "req-connector",
                        "items": page,
                        "nextOffset": next_offset,
                    }),
                ))
            }
            "POST" => create(&mut store, &project, body),
            _ => Some(problem(
                405,
                "METHOD_NOT_ALLOWED",
                "Method not allowed",
                "Only GET and POST are faked here.",
            )),
        },
        [_, _, _, inst] => {
            let inst = (*inst).to_string();
            match method {
                "GET" => match find_inst(&store, &project, &inst) {
                    Some(found) => Some((200, installation_json(found))),
                    None => Some(not_found()),
                },
                "PUT" => update(&mut store, &project, &inst, body),
                _ => Some(problem(
                    405,
                    "METHOD_NOT_ALLOWED",
                    "Method not allowed",
                    "Only GET and PUT are faked here.",
                )),
            }
        }
        [_, _, _, inst, action @ ("enable" | "disable")] => {
            let (inst, action) = ((*inst).to_string(), *action);
            if method != "POST" {
                return Some(problem(
                    405,
                    "METHOD_NOT_ALLOWED",
                    "Method not allowed",
                    "Only POST is faked here.",
                ));
            }
            match find_inst_mut(&mut store, &project, &inst) {
                Some(found) => {
                    let expected = body_u64(body, "expectedInstallationRevision");
                    if expected != Some(found.revision) {
                        return Some(conflict(
                            "CONNECTOR_CONFLICT",
                            "The installation revision is stale; nothing changed.",
                        ));
                    }
                    found.enabled = action == "enable";
                    found.revision += 1;
                    Some((200, installation_json(found)))
                }
                None => Some(not_found()),
            }
        }
        [_, _, _, inst, "runs"] => {
            let inst = (*inst).to_string();
            match method {
                "GET" => match find_inst(&store, &project, &inst) {
                    Some(found) => {
                        let limit = query_int(raw_path, "limit", 50) as usize;
                        let items: Vec<Value> =
                            found.runs.iter().take(limit).map(run_json).collect();
                        Some((200, json!({"requestId": "req-connector", "items": items})))
                    }
                    None => Some(not_found()),
                },
                "POST" => sync(&mut store, &project, &inst, headers, body),
                _ => Some(problem(
                    405,
                    "METHOD_NOT_ALLOWED",
                    "Method not allowed",
                    "Only GET and POST are faked here.",
                )),
            }
        }
        [_, _, _, inst, "runs", run] => {
            let (inst, run) = ((*inst).to_string(), (*run).to_string());
            if method != "GET" {
                return Some(problem(
                    405,
                    "METHOD_NOT_ALLOWED",
                    "Method not allowed",
                    "Only GET is faked here.",
                ));
            }
            match find_inst_mut(&mut store, &project, &inst) {
                Some(found) => {
                    settle_slow(found, &run);
                    match found.runs.iter().find(|item| item.handle == run) {
                        Some(item) => Some((200, run_json(item))),
                        None => Some(not_found()),
                    }
                }
                None => Some(not_found()),
            }
        }
        [_, _, _, inst, "runs", run, "retry"] => {
            let (inst, run) = ((*inst).to_string(), (*run).to_string());
            if method != "POST" {
                return Some(problem(
                    405,
                    "METHOD_NOT_ALLOWED",
                    "Method not allowed",
                    "Only POST is faked here.",
                ));
            }
            retry(&mut store, &project, &inst, &run, body)
        }
        _ => None,
    }
}

fn create(store: &mut ConnectorStore, project: &str, body: &Value) -> Option<(u16, Value)> {
    let connector_type =
        body_string(body, "connectorType").unwrap_or_else(|| "json-mock".to_string());
    if !matches!(
        connector_type.as_str(),
        "json-mock" | "teams" | "github-public-issues"
    ) {
        return Some(invalid("Unknown connectorType."));
    }
    let fixture_reference = body_string(body, "fixtureReference");
    let teams_handle = body_string(body, "teamsSetupHandle");
    let github_handle = body_string(body, "githubSetupHandle");
    let ready = match connector_type.as_str() {
        "teams" => teams_handle.is_some(),
        "github-public-issues" => github_handle.is_some(),
        _ => fixture_reference.is_some(),
    };
    if !ready {
        return Some(invalid(
            "The setup reference for this connector type is missing.",
        ));
    }
    if fixture_reference
        .as_deref()
        .is_some_and(|value| value.contains("forbidden"))
    {
        return Some(forbidden());
    }
    let capabilities: Vec<String> = match body.get("capabilities") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => vec!["inbound-import".to_string()],
    };
    let handle = store.next_handle("ci-created");
    let inst = Installation {
        handle: handle.clone(),
        connector_type: connector_type.clone(),
        capabilities,
        enabled: false,
        revision: 1,
        fixture_reference: fixture_reference
            .unwrap_or_else(|| format!("fixture://{connector_type}")),
        secret_configured: connector_type == "teams",
        runs: Vec::new(),
        sync_keys: HashMap::new(),
    };
    let response = installation_json(&inst);
    store
        .projects
        .entry(project.to_string())
        .or_default()
        .push(inst);
    Some((201, response))
}

fn update(
    store: &mut ConnectorStore,
    project: &str,
    handle: &str,
    body: &Value,
) -> Option<(u16, Value)> {
    let found = find_inst_mut(store, project, handle)?;
    let expected = body_u64(body, "expectedRevision");
    if expected != Some(found.revision) {
        return Some(conflict(
            "CONNECTOR_STALE",
            "The installation revision is stale; nothing was updated.",
        ));
    }
    if let Some(reference) = body_string(body, "fixtureReference") {
        found.fixture_reference = reference;
    }
    if let Some(Value::Array(items)) = body.get("capabilities") {
        found.capabilities = items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect();
    }
    if body_string(body, "teamsSetupHandle").is_some() && found.connector_type == "teams" {
        found.secret_configured = true;
    }
    found.revision += 1;
    Some((200, installation_json(found)))
}

fn sync(
    store: &mut ConnectorStore,
    project: &str,
    handle: &str,
    headers: &HashMap<String, String>,
    body: &Value,
) -> Option<(u16, Value)> {
    let key = headers.get("idempotency-key").cloned();
    // Idempotent replay is decided before the revision fence, mirroring
    // the orchestrator returning the recorded outcome for a known key.
    if let Some(key) = &key {
        if let Some(found) = find_inst(store, project, handle) {
            if let Some(run_handle) = found.sync_keys.get(key) {
                if let Some(run) = found.runs.iter().find(|run| &run.handle == run_handle) {
                    let mut replayed = run_json(run);
                    replayed["state"] = Value::String("replayed".to_string());
                    replayed["replayCount"] = Value::from(1);
                    return Some((200, replayed));
                }
            }
        }
    }
    let found = find_inst_mut(store, project, handle)?;
    if !found.enabled {
        return Some(conflict(
            "CONNECTOR_DISABLED",
            "The installation is disabled; nothing was run.",
        ));
    }
    let expected = body_u64(body, "expectedInstallationRevision");
    if expected != Some(found.revision) {
        return Some(conflict(
            "CONNECTOR_CONFLICT",
            "The installation revision is stale; nothing was run.",
        ));
    }
    let run = new_run(found, "cr-run");
    let response = run_json(&run);
    let status = 202;
    if let Some(key) = key {
        found.sync_keys.insert(key, run.handle.clone());
    }
    found.runs.push(run);
    Some((status, response))
}

fn retry(
    store: &mut ConnectorStore,
    project: &str,
    handle: &str,
    parent_handle: &str,
    body: &Value,
) -> Option<(u16, Value)> {
    let parent_revision = {
        let found = find_inst(store, project, handle)?;
        if !found.enabled {
            return Some(conflict(
                "CONNECTOR_DISABLED",
                "The installation is disabled; nothing was retried.",
            ));
        }
        match found.runs.iter().find(|run| run.handle == parent_handle) {
            // The server policy retries only failed runs; a succeeded
            // parent is a lifecycle conflict, not a new attempt.
            Some(parent) if parent.state != "failed" => {
                return Some(conflict(
                    "CONNECTOR_CONFLICT",
                    "Only a failed run can be retried; nothing was retried.",
                ));
            }
            Some(parent) => parent.revision,
            None => return Some(not_found()),
        }
    };
    let found = find_inst_mut(store, project, handle)?;
    if body_u64(body, "expectedInstallationRevision") != Some(found.revision)
        || body_u64(body, "expectedRunRevision") != Some(parent_revision)
    {
        return Some(conflict(
            "CONNECTOR_CONFLICT",
            "A revision is stale; nothing was retried.",
        ));
    }
    // A failed parent's claims are already completed server-side, so
    // its retry replays them: a fresh run in the replayed terminal
    // state (or the slow fixture's running one).
    let mut run = new_run(found, "cr-retry");
    if run.state == "failed" {
        run.state = "replayed".to_string();
        run.event_count = 1;
        run.replay_count = 1;
        run.failure_code = None;
    }
    let response = run_json(&run);
    found.runs.push(run);
    Some((202, response))
}
