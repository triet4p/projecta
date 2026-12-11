//! Fake note-store routes for the fixture runtime: project-scoped drafts
//! with idempotent creation, optimistic update and commit, committed-note
//! readback, explicit-span capture, and read-only assist proposals. The
//! semantics mirror the server contracts the client depends on.
use crate::fake_runtime_tests::{problem, HANDLE_A, HANDLE_B, REVISION};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
#[derive(Default)]
pub(crate) struct NoteStore {
    drafts: HashMap<String, Vec<Value>>,
    committed: HashMap<String, Vec<Value>>,
    draft_keys: HashMap<(String, String), (String, String)>,
    capture_keys: HashMap<(String, String), (String, Value)>,
    sequence: u64,
}
fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn canonical_draft(body: &Value) -> Option<(String, Value, String, String, Value)> {
    let title = body.get("title")?.as_str()?;
    if title.is_empty() {
        return None;
    }
    let items = body
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut projected: Vec<Value> = Vec::new();
    let mut cursor = 0usize;
    for (index, item) in items.iter().enumerate() {
        let item_type = item.get("itemType")?.as_str()?;
        let content = normalize_newlines(item.get("content")?.as_str()?);
        if content.is_empty() {
            return None;
        }
        let start = cursor;
        let end = start + content.chars().count();
        projected.push(json!({"itemType": item_type, "content": content, "startOffset": start, "endOffset": end}));
        cursor = end + usize::from(index + 1 < items.len());
    }
    let raw_text = projected
        .iter()
        .map(|item| item["content"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    let draft_status = body
        .get("draftStatus")
        .and_then(Value::as_str)
        .unwrap_or("draft")
        .to_string();
    let source = body.get("sourceMetadata").cloned().unwrap_or(Value::Null);
    Some((
        title.to_string(),
        json!(projected),
        raw_text,
        draft_status,
        source,
    ))
}

fn draft_response(
    parts: (String, Value, String, String, Value),
    draft_handle: &str,
    revision: u64,
    committed: Option<String>,
) -> Value {
    let (title, items, raw_text, draft_status, source) = parts;
    json!({
        "requestId": "req-fake-notes", "draftHandle": draft_handle, "revision": revision,
        "title": title, "items": items, "rawText": raw_text, "draftStatus": draft_status,
        "sourceMetadata": source, "committedNoteHandle": committed,
    })
}

fn committed_detail(note_handle: &str, title: &str, raw_text: &str, items: Value) -> Value {
    json!({
        "requestId": "req-fake-notes", "noteHandle": note_handle, "title": title,
        "rawText": raw_text, "author": "actor-1", "recordedAt": "2026-08-10T00:00:00Z",
        "items": items, "evidenceCoverage": 1.0, "candidateState": "pending-review",
    })
}

fn scoped_note_problem(
    handle: &str,
    headers: &std::collections::HashMap<String, String>,
) -> Option<(u16, Value)> {
    let scoped = headers.get("x-projecta-scoped-handle").map(String::as_str);
    let revision = headers
        .get("x-projecta-scoped-catalog-revision")
        .map(String::as_str);
    if scoped != Some(handle) || revision != Some(REVISION) {
        return Some(problem(
            409,
            "PROJECT_SCOPE_STALE",
            "Project scope is not current",
            "Refresh the project catalog and retry with a current project scope.",
        ));
    }
    if handle != HANDLE_A && handle != HANDLE_B {
        return Some(problem(
            404,
            "PROJECT_NOT_FOUND",
            "Project not found",
            "No such project.",
        ));
    }
    None
}

fn header_value<'a>(
    headers: &'a std::collections::HashMap<String, String>,
    name: &str,
) -> Option<&'a str> {
    headers.get(name).map(String::as_str)
}

fn slice_codepoints(text: &str, start: usize, end: usize) -> Option<String> {
    if end < start {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    chars.get(start..end).map(|slice| slice.iter().collect())
}

fn fake_capture(
    notes: &Arc<Mutex<NoteStore>>,
    headers: &std::collections::HashMap<String, String>,
    body: &Value,
) -> (u16, Value) {
    let handle = header_value(headers, "x-projecta-scoped-handle")
        .unwrap_or_default()
        .to_string();
    if let Some(problem) = scoped_note_problem(&handle, headers) {
        return problem;
    }
    let Some(key) = header_value(headers, "idempotency-key") else {
        return problem(
            422,
            "INVALID_REQUEST",
            "Idempotency key required",
            "Missing Idempotency-Key.",
        );
    };
    let key = key.to_string();
    let raw_text = body
        .get("rawText")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let normalized = normalize_newlines(&raw_text);
    let segments = body
        .get("segments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut previous_end = 0usize;
    let mut projected: Vec<Value> = Vec::new();
    for segment in &segments {
        let (Some(item_type), Some(start), Some(end), Some(text)) = (
            segment.get("type").and_then(Value::as_str),
            segment.get("startOffset").and_then(Value::as_u64),
            segment.get("endOffset").and_then(Value::as_u64),
            segment.get("text").and_then(Value::as_str),
        ) else {
            return problem(
                400,
                "INVALID_REQUEST",
                "Invalid capture",
                "Every segment needs type, offsets and text.",
            );
        };
        let (start, end) = (start as usize, end as usize);
        if start < previous_end
            || slice_codepoints(&normalized, start, end).as_deref() != Some(text)
        {
            return problem(
                400,
                "INVALID_REQUEST",
                "Invalid capture",
                "Segment text must equal its source range.",
            );
        }
        previous_end = end;
        projected.push(
            json!({"itemType": item_type, "content": text, "startOffset": start, "endOffset": end}),
        );
    }
    if normalized.is_empty() || segments.is_empty() {
        return problem(
            400,
            "INVALID_REQUEST",
            "Invalid capture",
            "Capture needs raw text and segments.",
        );
    }
    let fingerprint = body.to_string();
    let mut store = notes.lock().expect("notes lock");
    if let Some((seen, response)) = store.capture_keys.get(&(handle.clone(), key.clone())) {
        if seen == &fingerprint {
            return (200, response.clone());
        }
        return problem(
            409,
            "IDEMPOTENCY_KEY_REUSED",
            "Idempotency key reused",
            "The key belongs to a different capture.",
        );
    }
    store.sequence += 1;
    let sequence = store.sequence;
    let candidates: Vec<Value> = segments.iter().enumerate().map(|(index, _)| json!({
        "handle": format!("candidate-h-{:024x}", sequence * 100 + index as u64),
        "id": format!("cand-{sequence}-{index}"), "sourceItemId": format!("item-{sequence}-{index}"), "status": "extracted",
    })).collect();
    let response = json!({
        "requestId": "req-fake-notes",
        "note": {"id": format!("note-{sequence:02}"), "recordedAt": "2026-08-10T00:00:00Z"},
        "candidates": candidates,
    });
    let title = body
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Quick Note")
        .to_string();
    let detail = committed_detail(
        &format!("note-h-{:024x}", sequence + 5000),
        &title,
        &normalized,
        json!(projected),
    );
    store
        .committed
        .entry(handle.clone())
        .or_default()
        .push(detail);
    store
        .capture_keys
        .insert((handle, key), (fingerprint, response.clone()));
    (201, response)
}

pub(crate) fn fake_notes_route(
    notes: &Arc<Mutex<NoteStore>>,
    method: &str,
    path: &str,
    headers: &std::collections::HashMap<String, String>,
    body: &Value,
) -> Option<(u16, Value)> {
    if path == "/v1/quick-notes" {
        return Some(if method == "POST" {
            fake_capture(notes, headers, body)
        } else {
            problem(
                405,
                "METHOD_NOT_ALLOWED",
                "Method not allowed",
                "Capture needs POST.",
            )
        });
    }
    let rest = path.strip_prefix("/v1/projects/")?;
    let (handle, tail) = rest.split_once('/')?;
    if !(tail == "notes" || tail.starts_with("notes/")) {
        return None;
    }
    if let Some(already) = scoped_note_problem(handle, headers) {
        return Some(already);
    }
    let segments: Vec<&str> = tail.split('/').collect();
    let mut store = notes.lock().expect("notes lock");
    match segments.as_slice() {
        ["notes"] if method == "GET" => {
            let drafts = store.drafts.get(handle).cloned().unwrap_or_default();
            let committed: Vec<Value> = store.committed.get(handle).cloned().unwrap_or_default().iter().map(|detail| {
                let mut types: Vec<Value> = Vec::new();
                if let Some(items) = detail["items"].as_array() {
                    for item in items {
                        let item_type = item["itemType"].clone();
                        if !types.contains(&item_type) { types.push(item_type); }
                    }
                }
                json!({"handle": detail["noteHandle"], "title": detail["title"], "author": detail["author"], "recordedAt": detail["recordedAt"], "itemTypeSummary": types, "candidateState": detail["candidateState"], "evidenceCoverage": detail["evidenceCoverage"]})
            }).collect();
            Some((
                200,
                json!({"requestId": "req-fake-notes", "drafts": drafts, "committed": committed}),
            ))
        }
        ["notes", "drafts"] if method == "POST" => {
            let Some(key) = header_value(headers, "idempotency-key") else {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Idempotency key required",
                    "Missing Idempotency-Key.",
                ));
            };
            let key = key.to_string();
            let Some((title, items, raw_text, draft_status, source)) = canonical_draft(body) else {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Invalid draft",
                    "A draft needs a title and typed items.",
                ));
            };
            let fingerprint = body.to_string();
            if let Some((seen, draft_handle)) =
                store.draft_keys.get(&(handle.to_string(), key.clone()))
            {
                if seen != &fingerprint {
                    return Some(problem(
                        409,
                        "IDEMPOTENCY_KEY_REUSED",
                        "Idempotency key reused",
                        "The key belongs to a different draft.",
                    ));
                }
                let existing = store.drafts.get(handle).and_then(|drafts| {
                    drafts
                        .iter()
                        .find(|draft| draft["draftHandle"] == Value::String(draft_handle.clone()))
                        .cloned()
                });
                return Some(existing.map(|draft| (200, draft)).unwrap_or_else(|| {
                    problem(
                        404,
                        "RESOURCE_NOT_FOUND",
                        "Not found",
                        "Replayed draft vanished.",
                    )
                }));
            }
            store.sequence += 1;
            let draft_handle = format!("draft-h-{:024x}", store.sequence);
            let draft = draft_response(
                (title, items, raw_text, draft_status, source),
                &draft_handle,
                1,
                None,
            );
            store
                .draft_keys
                .insert((handle.to_string(), key), (fingerprint, draft_handle));
            store
                .drafts
                .entry(handle.to_string())
                .or_default()
                .push(draft.clone());
            Some((201, draft))
        }
        ["notes", "drafts", draft_handle] if method == "GET" => {
            let drafts = store.drafts.entry(handle.to_string()).or_default();
            match drafts
                .iter()
                .find(|draft| draft["draftHandle"] == *draft_handle)
            {
                Some(draft) => Some((200, draft.clone())),
                None => Some(problem(
                    404,
                    "RESOURCE_NOT_FOUND",
                    "Not found",
                    "The draft is not visible in this project.",
                )),
            }
        }
        ["notes", "drafts", draft_handle] if method == "PUT" => {
            let drafts = store.drafts.entry(handle.to_string()).or_default();
            let Some(index) = drafts
                .iter()
                .position(|draft| draft["draftHandle"] == *draft_handle)
            else {
                return Some(problem(
                    404,
                    "RESOURCE_NOT_FOUND",
                    "Not found",
                    "The draft is not visible in this project.",
                ));
            };
            let expected: Option<u64> =
                header_value(headers, "if-match").and_then(|value| value.parse().ok());
            let current_revision = drafts[index]["revision"].as_u64().unwrap_or_default();
            let committed = drafts[index]["committedNoteHandle"].as_str().is_some();
            if expected != Some(current_revision) || committed {
                return Some(problem(
                    409,
                    "NOTE_DRAFT_CONFLICT",
                    "Draft conflict",
                    "The draft revision is stale.",
                ));
            }
            let Some((title, items, raw_text, draft_status, source)) = canonical_draft(body) else {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Invalid draft",
                    "A draft needs a title and typed items.",
                ));
            };
            let draft_handle_owned = draft_handle.to_string();
            let updated = draft_response(
                (title, items, raw_text, draft_status, source),
                &draft_handle_owned,
                current_revision + 1,
                None,
            );
            drafts[index] = updated.clone();
            Some((200, updated))
        }
        ["notes", "drafts", draft_handle, "commit"] if method == "POST" => {
            if header_value(headers, "idempotency-key").is_none() {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Idempotency key required",
                    "Missing Idempotency-Key.",
                ));
            }
            let existing = store.drafts.get(handle).and_then(|drafts| {
                drafts
                    .iter()
                    .find(|draft| draft["draftHandle"] == *draft_handle)
                    .cloned()
            });
            let Some(mut committed) = existing else {
                return Some(problem(
                    404,
                    "RESOURCE_NOT_FOUND",
                    "Not found",
                    "The draft is not visible in this project.",
                ));
            };
            if committed["committedNoteHandle"].as_str().is_some() {
                return Some((200, committed));
            }
            if committed["items"]
                .as_array()
                .is_some_and(|items| items.is_empty())
            {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Invalid draft",
                    "A committed Note must contain an item.",
                ));
            }
            store.sequence += 1;
            let note_handle = format!("note-h-{:024x}", store.sequence + 5000);
            committed["draftStatus"] = json!("committed");
            committed["committedNoteHandle"] = Value::String(note_handle.clone());
            let detail = committed_detail(
                &note_handle,
                committed["title"].as_str().unwrap_or_default(),
                committed["rawText"].as_str().unwrap_or_default(),
                committed["items"].clone(),
            );
            let drafts = store.drafts.entry(handle.to_string()).or_default();
            if let Some(slot) = drafts
                .iter_mut()
                .find(|draft| draft["draftHandle"] == *draft_handle)
            {
                *slot = committed.clone();
            }
            store
                .committed
                .entry(handle.to_string())
                .or_default()
                .push(detail);
            Some((201, committed))
        }
        ["notes", "import"] if method == "POST" => {
            let Some(raw_text) = body.get("rawText").and_then(Value::as_str) else {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Invalid import",
                    "Assist needs rawText.",
                ));
            };
            let normalized = normalize_newlines(raw_text);
            let title = body.get("title").cloned().unwrap_or(Value::Null);
            if normalized.trim().is_empty() {
                Some((
                    200,
                    json!({"requestId": "req-fake-notes", "status": "abstained", "title": title, "proposals": [], "relations": [], "abstentionReason": "No supported proposal is present"}),
                ))
            } else {
                let first = normalized
                    .lines()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or_default()
                    .to_string();
                Some((
                    200,
                    json!({"requestId": "req-fake-notes", "status": "proposed", "title": title, "proposals": [{"itemType": "task", "content": first}], "relations": [], "abstentionReason": null}),
                ))
            }
        }
        ["notes", note_handle] if method == "GET" => {
            let found = store.committed.get(handle).and_then(|notes| {
                notes
                    .iter()
                    .find(|note| note["noteHandle"] == *note_handle)
                    .cloned()
            });
            Some(found.map(|note| (200, note)).unwrap_or_else(|| {
                problem(
                    404,
                    "RESOURCE_NOT_FOUND",
                    "Not found",
                    "The note is not visible in this project.",
                )
            }))
        }
        _ => Some(problem(
            404,
            "RESOURCE_NOT_FOUND",
            "Not found",
            "Unknown fake notes route.",
        )),
    }
}
