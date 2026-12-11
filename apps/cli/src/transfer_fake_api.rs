//! Fake portable-transfer routes for the fixture runtime.
//!
//! Mirrors the server contracts the CLI depends on: a scoped export that
//! returns archive bytes with SHA-256/size headers, a preview that hashes
//! the uploaded bytes and refuses anything that is not a plausible
//! archive, confirm-gated apply under a single-import ledger (a repeated
//! export is `alreadyImported`, never a second copy), status that only
//! exists once an apply completed (a pending preview is not found, like
//! the server), and previews owned by another actor that are invisible.
//! Archive bytes are deterministic synthetic content (`project=<handle>`
//! and `export=<id>` marker lines after a ZIP-like prefix) so tests can
//! preview exactly what an export produced.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::fake_runtime_tests::{problem, HANDLE_A, HANDLE_B, HANDLE_C, REVISION};
use crate::sha256::hex_digest;

const ACTOR: &str = "actor-1";

/// `(status, content-type, extra headers, body bytes)`.
pub(crate) type RawResponse = (u16, String, Vec<(String, String)>, Vec<u8>);

#[derive(Clone)]
struct Preview {
    project_id: String,
    project_name: String,
    export_id: String,
    sha256: String,
    size_bytes: u64,
    owner: Option<String>,
}

#[derive(Default)]
pub struct TransferStore {
    previews: HashMap<String, Preview>,
    results: HashMap<String, Preview>,
    ledger: HashMap<String, String>,
    applied_projects: HashSet<String>,
    sequence: u64,
}

impl TransferStore {
    /// Seed a preview owned by a different actor (cross-credential case).
    pub(crate) fn seed_foreign_preview(&mut self, token: &str, archive: &[u8]) {
        let (project_id, project_name) =
            project_of(archive).unwrap_or_else(|| ("beta".to_string(), "Fixture B".to_string()));
        self.previews.insert(
            token.to_string(),
            Preview {
                project_id,
                project_name,
                export_id: export_id_of(archive),
                sha256: hex_digest(archive),
                size_bytes: archive.len() as u64,
                owner: None,
            },
        );
    }

    pub(crate) fn applied_projects(&self) -> Vec<String> {
        let mut values: Vec<String> = self.applied_projects.iter().cloned().collect();
        values.sort();
        values
    }
}

fn project_of(archive: &[u8]) -> Option<(String, String)> {
    let text = String::from_utf8_lossy(archive);
    let handle = text
        .lines()
        .find_map(|line| line.strip_prefix("project="))?;
    match handle {
        HANDLE_A => Some(("alpha".to_string(), "Dự án A".to_string())),
        HANDLE_B => Some(("beta".to_string(), "Fixture B".to_string())),
        HANDLE_C => Some(("gamma".to_string(), "Empty C".to_string())),
        _ => None,
    }
}

fn export_id_of(archive: &[u8]) -> String {
    let text = String::from_utf8_lossy(archive);
    text.lines()
        .find_map(|line| line.strip_prefix("export="))
        .map(str::to_string)
        .unwrap_or_else(|| format!("export-{}", &hex_digest(archive)[..8]))
}

fn archive_for(handle: &str) -> Vec<u8> {
    format!(
        "PK\u{3}\u{4}fake-portable-archive\nproject={handle}\nexport=export-{handle}\nseed=deterministic-fixture\n"
    )
    .into_bytes()
}

fn problem_raw(status: u16, code: &str, title: &str, detail: &str) -> RawResponse {
    let (_, body) = problem(status, code, title, detail);
    (
        status,
        "application/json".to_string(),
        vec![("X-Request-Id".to_string(), "req-transfer".to_string())],
        body.to_string().into_bytes(),
    )
}

fn json_raw(status: u16, body: Value) -> RawResponse {
    (
        status,
        "application/json".to_string(),
        vec![("X-Request-Id".to_string(), "req-transfer".to_string())],
        body.to_string().into_bytes(),
    )
}

fn not_found() -> RawResponse {
    problem_raw(
        404,
        "IMPORT_NOT_FOUND",
        "Portable import not found",
        "No completed or pending import exists for this token in this installation.",
    )
}

fn export_route(path: &str, headers: &HashMap<String, String>, json_body: &Value) -> RawResponse {
    let handle = path
        .strip_prefix("/v1/projects/")
        .and_then(|rest| rest.strip_suffix("/exports"))
        .unwrap_or_default();
    let scoped_handle = headers.get("x-projecta-scoped-handle").map(String::as_str);
    let scoped_revision = headers
        .get("x-projecta-scoped-catalog-revision")
        .map(String::as_str);
    if scoped_handle != Some(handle) || scoped_revision != Some(REVISION) {
        return problem_raw(
            409,
            "PROJECT_SCOPE_STALE",
            "Project scope is not current",
            "Refresh the project catalog and retry with a current project scope.",
        );
    }
    if !matches!(handle, HANDLE_A | HANDLE_B | HANDLE_C) {
        return problem_raw(
            404,
            "PROJECT_NOT_FOUND",
            "Project not found",
            "No such project.",
        );
    }
    if json_body.get("confirmed") != Some(&Value::Bool(true)) {
        return problem_raw(
            409,
            "EXPORT_CONFIRMATION_REQUIRED",
            "Portable export failed",
            "Confirmation is required to export a project package.",
        );
    }
    let archive = archive_for(handle);
    let reported_sha = if handle == HANDLE_B {
        // Deterministic integrity-failure trigger: the header digest does
        // not describe the bytes that follow, so the client must refuse
        // rather than keep the file.
        hex_digest(b"not the archive that was sent")
    } else {
        hex_digest(&archive)
    };
    (
        200,
        "application/zip".to_string(),
        vec![
            ("X-Request-Id".to_string(), "req-export".to_string()),
            ("X-Projecta-Export-SHA256".to_string(), reported_sha),
            (
                "X-Projecta-Export-Size-Bytes".to_string(),
                archive.len().to_string(),
            ),
        ],
        archive,
    )
}

fn preview_json(token: &str, preview: &Preview, already_imported: bool) -> Value {
    json!({
        "importId": token,
        "projectId": preview.project_id,
        "projectName": preview.project_name,
        "exportId": preview.export_id,
        "exportedAt": "2026-12-11T00:00:00Z",
        "archiveSha256": preview.sha256,
        "sizeBytes": preview.size_bytes,
        "destinationAction": if already_imported { "already-imported" } else { "add-project" },
        "counts": {
            "namedGraphs": 5,
            "evidenceObjects": 1,
            "workflowRecords": 2,
            "connectorRecords": 1,
            "reviewReceipts": 0,
            "correctionBurdenEvents": 0,
        },
        "plaintextWarning": "This archive is plaintext and is not encrypted; anyone with the file can read it.",
    })
}

pub(crate) fn fake_transfer_route(
    store: &Arc<Mutex<TransferStore>>,
    method: &str,
    raw_path: &str,
    headers: &HashMap<String, String>,
    body: &[u8],
    json_body: &Value,
) -> Option<RawResponse> {
    let path = raw_path.split('?').next().unwrap_or(raw_path);
    let is_export =
        method == "POST" && path.starts_with("/v1/projects/") && path.ends_with("/exports");
    let is_preview = method == "POST" && path == "/v1/imports/previews";
    let segments: Vec<&str> = path.split('/').collect();
    let is_apply = method == "POST"
        && segments.len() == 6
        && segments[1] == "v1"
        && segments[2] == "imports"
        && segments[3] == "previews"
        && segments[5] == "apply";
    let is_cancel = method == "DELETE"
        && segments.len() == 5
        && segments[1] == "v1"
        && segments[2] == "imports"
        && segments[3] == "previews";
    let is_status =
        method == "GET" && segments.len() == 4 && segments[1] == "v1" && segments[2] == "imports";
    if !(is_export || is_preview || is_apply || is_cancel || is_status) {
        return None;
    }
    let mut store = store.lock().expect("transfer store lock");
    if is_export {
        return Some(export_route(path, headers, json_body));
    }
    if is_preview {
        if !body.starts_with(b"PK") || project_of(body).is_none() {
            return Some(problem_raw(
                409,
                "IMPORT_PACKAGE_INVALID",
                "Portable import failed",
                "The project package is not a valid portable archive.",
            ));
        }
        let (project_id, project_name) = project_of(body).expect("project marker present");
        store.sequence += 1;
        let token = format!("import-token-{:04}", store.sequence);
        let preview = Preview {
            project_id,
            project_name,
            export_id: export_id_of(body),
            sha256: hex_digest(body),
            size_bytes: body.len() as u64,
            owner: Some(ACTOR.to_string()),
        };
        let already = store.ledger.contains_key(&preview.export_id);
        let response = preview_json(&token, &preview, already);
        store.previews.insert(token, preview);
        return Some(json_raw(200, response));
    }
    if is_apply {
        if json_body.get("confirmed") != Some(&Value::Bool(true)) {
            return Some(problem_raw(
                400,
                "IMPORT_CONFIRMATION_REQUIRED",
                "Portable import failed",
                "Confirm the reviewed project package before applying it.",
            ));
        }
        let token = segments[4];
        let Some(preview) = store.previews.get(token).cloned() else {
            return Some(not_found());
        };
        if preview.owner.as_deref() != Some(ACTOR) {
            return Some(not_found());
        }
        store.previews.remove(token);
        if store.ledger.contains_key(&preview.export_id) {
            return Some(json_raw(
                200,
                json!({
                    "projectId": preview.project_id,
                    "projectName": preview.project_name,
                    "alreadyImported": true,
                    "restartRequired": false,
                }),
            ));
        }
        store
            .ledger
            .insert(preview.export_id.clone(), preview.sha256.clone());
        store.applied_projects.insert(preview.project_id.clone());
        store.results.insert(token.to_string(), preview.clone());
        return Some(json_raw(
            200,
            json!({
                "projectId": preview.project_id,
                "projectName": preview.project_name,
                "alreadyImported": false,
                "restartRequired": false,
                "nextAction": "The project is available from the Projects list. It was not selected automatically.",
            }),
        ));
    }
    if is_cancel {
        let token = segments[4];
        let owned = store
            .previews
            .get(token)
            .is_some_and(|preview| preview.owner.as_deref() == Some(ACTOR));
        if !owned {
            return Some(not_found());
        }
        store.previews.remove(token);
        return Some(json_raw(200, json!({"requestId": "req-transfer"})));
    }
    // status
    let token = segments[3];
    let Some(preview) = store.results.get(token) else {
        return Some(not_found());
    };
    if preview.owner.as_deref() != Some(ACTOR) {
        return Some(not_found());
    }
    Some(json_raw(
        200,
        json!({
            "importId": token,
            "status": "complete",
            "projectId": preview.project_id,
            "projectName": preview.project_name,
        }),
    ))
}
