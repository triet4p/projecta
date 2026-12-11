//! Note commands against the shared local runtime.
//!
//! Every command is bound to one project by a request-local scoped intent
//! (opaque handle plus catalog revision), exactly like project discovery.
//! Capture, draft creation, draft update, and draft commit are separate
//! steps: capture forwards the caller's explicit source spans unchanged
//! (the client never picks quotes or repairs offsets), assist only surfaces
//! the server's proposals without saving anything, and a proposal is
//! committed only when the caller separately creates and commits a draft.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::args::ParsedArgs;
use serde_json::Value;

use crate::commands::{
    api_request, header_safe, parse_limit, scoped_project, ApiSuccess, CommandContext,
};
use crate::envelope::{CliError, Outcome, EXIT_STALE, EXIT_UNEXPECTED, EXIT_USAGE};
use crate::http;

const SCOPED_OPTIONS: &[&str] = &["project", "catalog-revision"];
const WRITE_OPTIONS: &[&str] = &["project", "catalog-revision", "idempotency-key"];
const REVISION_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "idempotency-key",
    "revision",
    "if-match",
    "expected-revision",
];

pub fn dispatch_note(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    let is_group = |word: &str| matches!(word, "note" | "notes");
    let is_draft = |word: &str| matches!(word, "draft" | "drafts");
    match words.as_slice() {
        [group, "list"] if is_group(group) => note_list(parsed, context),
        [group, "draft", "list"] | [group, "drafts", "list"] if is_group(group) => {
            note_list(parsed, context)
        }
        [group, "show", handle] if is_group(group) => note_show(parsed, context, handle),
        [group, second, "create"] if is_group(group) && is_draft(second) => {
            draft_create(parsed, context)
        }
        [group, second, "show", handle] if is_group(group) && is_draft(second) => {
            draft_show(parsed, context, handle)
        }
        [group, second, "update", handle] if is_group(group) && is_draft(second) => {
            draft_update(parsed, context, handle)
        }
        [group, second, "commit", handle] if is_group(group) && is_draft(second) => {
            draft_commit(parsed, context, handle)
        }
        [group, "capture"] if is_group(group) => note_capture(parsed, context),
        [group, "assist"] | [group, "import"] if is_group(group) => note_assist(parsed, context),
        [group, ..] if is_group(group) => Err(CliError::usage(format!(
            "Unknown command '{}'. Run with --help for usage.",
            words.join(" ")
        ))),
        _ => Err(CliError::usage(
            "Unknown note command. Run with --help for usage.",
        )),
    }
}

/// One `--input` DTO after envelope fields (API version, idempotency key,
/// expected revision, project binding) have been lifted out of the body
/// that is forwarded to the API.
pub(crate) struct Dto {
    pub(crate) body: Value,
    pub(crate) idempotency_key: Option<String>,
    pub(crate) revision: Option<String>,
    pub(crate) project: Option<String>,
    pub(crate) catalog_revision: Option<String>,
}

const META_KEYS: &[&str] = &[
    "apiVersion",
    "schemaVersion",
    "idempotencyKey",
    "idempotency_key",
    "expectedRevision",
    "revision",
    "ifMatch",
    "project",
    "projectHandle",
    "catalogRevision",
];

fn meta_string(object: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        match object.get(*key) {
            Some(Value::String(text)) if !text.is_empty() => return Some(text.clone()),
            Some(Value::Number(number)) => return Some(number.to_string()),
            _ => {}
        }
    }
    None
}

fn check_api_version(object: &serde_json::Map<String, Value>) -> Result<(), CliError> {
    for key in ["apiVersion", "schemaVersion"] {
        if let Some(version) = object.get(key) {
            let accepted = match version {
                Value::Number(number) => number.as_u64() == Some(1),
                Value::String(text) => matches!(text.as_str(), "1" | "1.0" | "v1"),
                _ => false,
            };
            if !accepted {
                return Err(CliError::new(
                    EXIT_USAGE,
                    "INPUT_INVALID",
                    format!("Unsupported input {key} {version}; this client speaks version 1."),
                ));
            }
        }
    }
    Ok(())
}

/// Read the `--input` body as a DTO. Both the bare API DTO and a wrapped
/// envelope (`{"apiVersion":1,"idempotencyKey":"…","expectedRevision":1,
/// "body":{…}}`, with `dto`/`payload` accepted for `body`) are supported;
/// envelope fields are consumed here and never forwarded, because the API
/// carries the key and revision in headers, not in the DTO.
pub(crate) fn extract_dto(
    parsed: &ParsedArgs,
    required: bool,
    command: &str,
) -> Result<Option<Dto>, CliError> {
    let Some(raw) = &parsed.input_body else {
        if required {
            return Err(CliError::usage(format!(
                "Option --input <path|-> is required for '{command}'."
            )));
        }
        return Ok(None);
    };
    let Some(object) = raw.as_object() else {
        return Err(CliError::new(
            EXIT_USAGE,
            "INPUT_INVALID",
            "Input JSON must be an object DTO.",
        ));
    };
    check_api_version(object)?;
    let nested = ["body", "dto", "payload"]
        .iter()
        .find_map(|key| object.get(*key).filter(|value| value.is_object()));
    let mut body = nested
        .cloned()
        .unwrap_or_else(|| Value::Object(object.clone()));
    if let Some(body_object) = body.as_object_mut() {
        for key in META_KEYS {
            body_object.remove(*key);
        }
    }
    Ok(Some(Dto {
        body,
        idempotency_key: meta_string(object, &["idempotencyKey", "idempotency_key"]),
        revision: meta_string(object, &["expectedRevision", "revision", "ifMatch"]),
        project: meta_string(object, &["project", "projectHandle"]),
        catalog_revision: meta_string(object, &["catalogRevision"]),
    }))
}

fn dto_refs(dto: Option<&Dto>) -> (Option<String>, Option<String>) {
    match dto {
        Some(dto) => (dto.project.clone(), dto.catalog_revision.clone()),
        None => (None, None),
    }
}

fn generated_key() -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::SeqCst);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    format!("cli-{}-{nanos}-{sequence}", std::process::id())
}

/// The idempotency key for a write: the `--idempotency-key` flag first,
/// then the DTO's own key, then a fresh per-invocation key. A supplied key
/// is sent unchanged so a replay reaches the server as a replay.
pub(crate) fn idempotency_key(parsed: &ParsedArgs, dto: Option<&Dto>) -> Result<String, CliError> {
    let key = parsed
        .option("idempotency-key")
        .filter(|value| !value.is_empty())
        .or_else(|| dto.and_then(|dto| dto.idempotency_key.clone()))
        .unwrap_or_else(generated_key);
    if !header_safe(&key) {
        return Err(CliError::usage(
            "Option --idempotency-key must be printable ASCII without spaces (at most 128 characters).",
        ));
    }
    Ok(key)
}

/// The expected draft revision from `--revision`/`--if-match`/
/// `--expected-revision` (any one, consistently) or the DTO, normalized to
/// its decimal form. `None` means the caller supplied none.
pub(crate) fn expected_revision(
    parsed: &ParsedArgs,
    dto: Option<&Dto>,
) -> Result<Option<String>, CliError> {
    let mut flag_values: Vec<String> = Vec::new();
    for name in ["revision", "if-match", "expected-revision"] {
        if let Some(value) = parsed.option(name).filter(|value| !value.is_empty()) {
            flag_values.push(value);
        }
    }
    let raw = match flag_values.split_first() {
        Some((first, rest)) => {
            if rest.iter().any(|value| value != first) {
                return Err(CliError::usage(
                    "Options --revision, --if-match and --expected-revision disagree.",
                ));
            }
            Some(first.clone())
        }
        None => dto.and_then(|dto| dto.revision.clone()),
    };
    match raw {
        None => Ok(None),
        Some(text) => match text.trim().parse::<u64>() {
            Ok(value) if value >= 1 => Ok(Some(value.to_string())),
            _ => Err(CliError::usage(
                "Draft revision must be a positive integer (for example --revision 2).",
            )),
        },
    }
}

pub(crate) fn scoped(
    parsed: &ParsedArgs,
    context: &CommandContext,
    dto: Option<&Dto>,
) -> Result<(String, String), CliError> {
    let (project, catalog_revision) = dto_refs(dto);
    scoped_project(parsed, context, project, catalog_revision)
}

pub(crate) fn scoped_headers<'a>(handle: &'a str, revision: &'a str) -> [(&'a str, &'a str); 2] {
    [
        ("X-Projecta-Scoped-Handle", handle),
        ("X-Projecta-Scoped-Catalog-Revision", revision),
    ]
}

pub(crate) fn check_handle(handle: &str, what: &str) -> Result<(), CliError> {
    if !header_safe(handle) {
        return Err(CliError::usage(format!(
            "The {what} handle must be printable ASCII without spaces."
        )));
    }
    Ok(())
}

pub(crate) fn outcome(success: ApiSuccess, text: String) -> Outcome {
    Outcome::new(success.body, text).with_correlation(success.request_id, success.operation_id)
}

fn api_draft(
    context: &CommandContext,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
) -> Result<ApiSuccess, CliError> {
    api_request(context, method, path, headers, body)
}

fn notes_path(handle: &str) -> String {
    format!("/v1/projects/{}/notes", http::encode_path_segment(handle))
}

fn draft_path(handle: &str, draft: &str) -> String {
    format!(
        "{}/drafts/{}",
        notes_path(handle),
        http::encode_path_segment(draft)
    )
}

fn note_list(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(&["project", "catalog-revision", "limit"], "note list")?;
    let limit = parse_limit(parsed)?;
    let dto = extract_dto(parsed, false, "note list")?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!("{}?limit={limit}", notes_path(&handle));
    let success = api_get_scoped(context, &path, &handle, &revision)?;
    let text = render_note_list(&success.body);
    Ok(outcome(success, text))
}

pub(crate) fn api_get_scoped(
    context: &CommandContext,
    path: &str,
    handle: &str,
    revision: &str,
) -> Result<ApiSuccess, CliError> {
    api_request(
        context,
        "GET",
        path,
        &scoped_headers(handle, revision),
        None,
    )
}

fn note_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    note_handle: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "note show")?;
    check_handle(note_handle, "note")?;
    let dto = extract_dto(parsed, false, "note show")?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!(
        "{}/{}",
        notes_path(&handle),
        http::encode_path_segment(note_handle)
    );
    let success = api_get_scoped(context, &path, &handle, &revision)?;
    let text = render_note_detail(&success.body);
    Ok(outcome(success, text))
}

fn draft_create(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(WRITE_OPTIONS, "note draft create")?;
    let dto = extract_dto(parsed, true, "note draft create")?.expect("required-checked");
    let key = idempotency_key(parsed, Some(&dto))?;
    let (handle, revision) = scoped(parsed, context, Some(&dto))?;
    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("Idempotency-Key", key.as_str()));
    let path = format!("{}/drafts", notes_path(&handle));
    let success = api_draft(context, "POST", &path, &headers, Some(&dto.body))?;
    let text = render_draft(&success.body, success.status == 200);
    Ok(outcome(success, text))
}

fn fetch_draft(
    context: &CommandContext,
    handle: &str,
    revision: &str,
    draft_handle: &str,
) -> Result<ApiSuccess, CliError> {
    api_get_scoped(context, &draft_path(handle, draft_handle), handle, revision)
}

fn draft_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    draft_handle: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "note draft show")?;
    check_handle(draft_handle, "draft")?;
    let dto = extract_dto(parsed, false, "note draft show")?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let success = fetch_draft(context, &handle, &revision, draft_handle)?;
    let text = render_draft(&success.body, false);
    Ok(outcome(success, text))
}

fn draft_update(
    parsed: &ParsedArgs,
    context: &CommandContext,
    draft_handle: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(REVISION_OPTIONS, "note draft update")?;
    check_handle(draft_handle, "draft")?;
    let dto = extract_dto(parsed, true, "note draft update")?.expect("required-checked");
    let (handle, revision) = scoped(parsed, context, Some(&dto))?;
    // The revision the update must match: supplied by the caller when given
    // (a stale one is refused by the server before anything is written),
    // otherwise read from the current draft so a plain update still works.
    let expected = match expected_revision(parsed, Some(&dto))? {
        Some(value) => value,
        None => {
            let current = fetch_draft(context, &handle, &revision, draft_handle)?;
            current
                .body
                .get("revision")
                .and_then(|value| match value {
                    Value::Number(number) => number.as_u64().map(|n| n.to_string()),
                    Value::String(text) => text.parse::<u64>().ok().map(|n| n.to_string()),
                    _ => None,
                })
                .ok_or_else(|| {
                    CliError::new(
                        EXIT_UNEXPECTED,
                        "API_RESPONSE_INVALID",
                        "The draft response carried no revision.",
                    )
                })?
        }
    };
    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("If-Match", expected.as_str()));
    let success = api_draft(
        context,
        "PUT",
        &draft_path(&handle, draft_handle),
        &headers,
        Some(&dto.body),
    )?;
    let text = render_draft(&success.body, false);
    Ok(outcome(success, text))
}

fn draft_commit(
    parsed: &ParsedArgs,
    context: &CommandContext,
    draft_handle: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(REVISION_OPTIONS, "note draft commit")?;
    check_handle(draft_handle, "draft")?;
    let dto = extract_dto(parsed, false, "note draft commit")?;
    let key = idempotency_key(parsed, dto.as_ref())?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    if let Some(expected) = expected_revision(parsed, dto.as_ref())? {
        let current = fetch_draft(context, &handle, &revision, draft_handle)?;
        let actual = current.body.get("revision").and_then(|value| match value {
            Value::Number(number) => number.as_u64().map(|n| n.to_string()),
            Value::String(text) => text.parse::<u64>().ok().map(|n| n.to_string()),
            _ => None,
        });
        if actual.as_deref() != Some(expected.as_str()) {
            return Err(CliError::new(
                EXIT_STALE,
                "NOTE_DRAFT_CONFLICT",
                "The draft revision is stale; nothing was committed.",
            )
            .with_correlation(current.request_id, current.operation_id, None));
        }
    }
    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("Idempotency-Key", key.as_str()));
    let path = format!("{}/commit", draft_path(&handle, draft_handle));
    let success = api_draft(context, "POST", &path, &headers, None)?;
    let text = render_draft(&success.body, success.status == 200);
    Ok(outcome(success, text))
}

fn note_capture(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(WRITE_OPTIONS, "note capture")?;
    let dto = extract_dto(parsed, true, "note capture")?.expect("required-checked");
    let key = idempotency_key(parsed, Some(&dto))?;
    let (handle, revision) = scoped(parsed, context, Some(&dto))?;
    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("Idempotency-Key", key.as_str()));
    // The DTO is forwarded exactly as supplied: explicit source spans in
    // Unicode code points over the normalized raw text. The client picks
    // no quotes and repairs no offsets; the server refuses mismatches
    // before anything is captured.
    let success = api_draft(
        context,
        "POST",
        "/v1/quick-notes",
        &headers,
        Some(&dto.body),
    )?;
    let text = render_capture(&success.body, success.status == 200);
    Ok(outcome(success, text))
}

fn note_assist(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "note assist")?;
    let dto = extract_dto(parsed, true, "note assist")?.expect("required-checked");
    let (handle, revision) = scoped(parsed, context, Some(&dto))?;
    let path = format!("{}/import", notes_path(&handle));
    let success = api_draft(
        context,
        "POST",
        &path,
        &scoped_headers(&handle, &revision),
        Some(&dto.body),
    )?;
    let text = render_assist(&success.body);
    Ok(outcome(success, text))
}

// ---------------------------------------------------------------------------
// Text rendering. Human-readable lines only; no ANSI, no padding tricks.
// ---------------------------------------------------------------------------

fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "-".to_string(),
        other => other.to_string(),
    }
}

fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
    static MISSING: Value = Value::Null;
    value.get(name).unwrap_or(&MISSING)
}

fn render_items(body: &Value, lines: &mut Vec<String>) {
    if let Some(items) = body.get("items").and_then(Value::as_array) {
        for item in items {
            lines.push(format!(
                "- {} [{}-{}] {}",
                value_text(field(item, "itemType")),
                value_text(field(item, "startOffset")),
                value_text(field(item, "endOffset")),
                value_text(field(item, "content")),
            ));
        }
    }
}

fn render_draft(body: &Value, replayed: bool) -> String {
    let heading = if replayed {
        "Draft (idempotent replay)."
    } else {
        "Draft."
    };
    let mut lines = vec![
        heading.to_string(),
        format!("Draft handle: {}", value_text(field(body, "draftHandle"))),
        format!("Revision: {}", value_text(field(body, "revision"))),
        format!("Status: {}", value_text(field(body, "draftStatus"))),
        format!("Title: {}", value_text(field(body, "title"))),
        format!(
            "Committed note: {}",
            value_text(field(body, "committedNoteHandle"))
        ),
    ];
    render_items(body, &mut lines);
    lines.join("\n")
}

fn render_note_list(body: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    if let Some(drafts) = body.get("drafts").and_then(Value::as_array) {
        lines.push(format!("Drafts ({}):", drafts.len()));
        for draft in drafts {
            lines.push(format!(
                "- {} revision {} status {} title {}",
                value_text(field(draft, "draftHandle")),
                value_text(field(draft, "revision")),
                value_text(field(draft, "draftStatus")),
                value_text(field(draft, "title")),
            ));
        }
    }
    if let Some(committed) = body.get("committed").and_then(Value::as_array) {
        lines.push(format!("Notes ({}):", committed.len()));
        for note in committed {
            lines.push(format!(
                "- {} title {} candidates {}",
                value_text(field(note, "handle")),
                value_text(field(note, "title")),
                value_text(field(note, "candidateState")),
            ));
        }
    }
    if lines.iter().all(|line| line.ends_with("(0):")) {
        lines.push("No notes or drafts in this project.".to_string());
    }
    lines.join("\n")
}

fn render_note_detail(body: &Value) -> String {
    let mut lines = vec![
        format!("Note: {}", value_text(field(body, "noteHandle"))),
        format!("Title: {}", value_text(field(body, "title"))),
        format!("Author: {}", value_text(field(body, "author"))),
        format!("Recorded: {}", value_text(field(body, "recordedAt"))),
        format!(
            "Candidates: {} (evidence coverage {})",
            value_text(field(body, "candidateState")),
            value_text(field(body, "evidenceCoverage")),
        ),
        format!("Raw text: {}", value_text(field(body, "rawText"))),
    ];
    render_items(body, &mut lines);
    lines.join("\n")
}

fn render_capture(body: &Value, replayed: bool) -> String {
    let note = field(body, "note");
    let mut lines = vec![
        if replayed {
            "Captured (idempotent replay).".to_string()
        } else {
            "Captured.".to_string()
        },
        format!("Note ID: {}", value_text(field(note, "id"))),
        format!("Recorded: {}", value_text(field(note, "recordedAt"))),
    ];
    if let Some(candidates) = body.get("candidates").and_then(Value::as_array) {
        lines.push(format!("Candidates ({}):", candidates.len()));
        for candidate in candidates {
            lines.push(format!(
                "- {} status {} source item {}",
                value_text(field(candidate, "handle")),
                value_text(field(candidate, "status")),
                value_text(field(candidate, "sourceItemId")),
            ));
        }
    }
    lines
        .push("Find this note with 'note list'; use its handle there for 'note show'.".to_string());
    lines.join("\n")
}

fn render_assist(body: &Value) -> String {
    let mut lines = vec![
        "Assist proposals (surfaced only; nothing was saved or committed).".to_string(),
        format!("Status: {}", value_text(field(body, "status"))),
    ];
    if let Some(title) = body.get("title").filter(|value| !value.is_null()) {
        lines.push(format!("Title: {}", value_text(title)));
    }
    if let Some(reason) = body
        .get("abstentionReason")
        .filter(|value| !value.is_null())
    {
        lines.push(format!("Abstention: {}", value_text(reason)));
    }
    if let Some(proposals) = body.get("proposals").and_then(Value::as_array) {
        for proposal in proposals {
            lines.push(format!(
                "- {} {}",
                value_text(field(proposal, "itemType")),
                value_text(field(proposal, "content")),
            ));
        }
    }
    if let Some(relations) = body.get("relations").and_then(Value::as_array) {
        for relation in relations {
            lines.push(format!(
                "- relation {} {} -> {}",
                value_text(field(relation, "relation")),
                value_text(field(relation, "sourceIndex")),
                value_text(field(relation, "targetIndex")),
            ));
        }
    }
    lines.push(
        "To keep a proposal, create a draft from it with 'note draft create', then commit that draft."
            .to_string(),
    );
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{check_api_version, meta_string};
    use serde_json::json;

    #[test]
    fn api_version_one_is_accepted_and_others_refused() {
        let ok = json!({"apiVersion": 1})
            .as_object()
            .expect("object")
            .clone();
        assert!(check_api_version(&ok).is_ok());
        let ok_text = json!({"apiVersion": "v1"})
            .as_object()
            .expect("object")
            .clone();
        assert!(check_api_version(&ok_text).is_ok());
        let bad = json!({"apiVersion": 2})
            .as_object()
            .expect("object")
            .clone();
        let error = check_api_version(&bad).expect_err("version 2 refused");
        assert_eq!(error.exit, 2);
    }

    #[test]
    fn meta_fields_read_strings_and_numbers() {
        let object = json!({"revision": 3, "idempotencyKey": "k-1"})
            .as_object()
            .expect("object")
            .clone();
        assert_eq!(meta_string(&object, &["revision"]), Some("3".to_string()));
        assert_eq!(
            meta_string(&object, &["idempotencyKey"]),
            Some("k-1".to_string())
        );
        assert_eq!(meta_string(&object, &["missing"]), None);
    }
}
