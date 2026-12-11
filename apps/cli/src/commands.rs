//! Business commands against the shared local runtime.
//!
//! Every project command attaches to the one verified runtime, sends its
//! project scope as a request-local intent (opaque handle plus catalog
//! revision), and never reads or mutates the Desktop's stored selection.
//! A stopped runtime is reported, never started implicitly.

use std::time::Duration;

use serde_json::{json, Value};

use crate::args::ParsedArgs;
use crate::envelope::{
    exit_for_api, CliError, Outcome, EXIT_CONFLICT, EXIT_DOMAIN, EXIT_NOT_READY, EXIT_UNEXPECTED,
};
use crate::http;
use crate::roots::Roots;
use crate::runtime::{self, Discovery};

#[derive(Debug, Clone)]
pub struct CommandContext {
    pub roots: Roots,
    pub api_port: u16,
    pub start_deadline: Duration,
    pub stop_deadline: Duration,
}

pub fn dispatch(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("note" | "notes")
    ) {
        return crate::notes::dispatch_note(parsed, context);
    }
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("review" | "reviews")
    ) {
        return crate::review::dispatch_review(parsed, context);
    }
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("graph" | "graphs")
    ) {
        return crate::graph::dispatch_graph(parsed, context);
    }
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("qa" | "ask")
    ) {
        return crate::graph::dispatch_qa(parsed, context);
    }
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("connector" | "connectors")
    ) {
        return crate::connectors::dispatch_connector(parsed, context);
    }
    if matches!(
        parsed.positionals.first().map(String::as_str),
        Some("project")
    ) && matches!(
        parsed.positionals.get(1).map(String::as_str),
        Some("export" | "import")
    ) {
        return crate::transfer::dispatch_transfer(parsed, context);
    }
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["runtime", "status"] => {
            parsed.reject_foreign_options(&[], "runtime status")?;
            runtime_status(context)
        }
        ["runtime", "start"] => {
            parsed.reject_foreign_options(&[], "runtime start")?;
            runtime_start(context)
        }
        ["runtime", "stop"] => {
            parsed.reject_foreign_options(&["runtime-id"], "runtime stop")?;
            runtime_stop(parsed, context)
        }
        ["project", "list"] => {
            parsed.reject_foreign_options(&["limit"], "project list")?;
            project_list(parsed, context)
        }
        ["project", "show"] => {
            parsed.reject_foreign_options(&["project", "catalog-revision"], "project show")?;
            project_show(parsed, context, false)
        }
        ["project", "overview"] => {
            parsed.reject_foreign_options(&["project", "catalog-revision"], "project overview")?;
            project_show(parsed, context, true)
        }
        [] => Err(CliError::usage(
            "A command is required. Run with --help for usage.",
        )),
        [group, ..] if !matches!(*group, "runtime" | "project") => Err(CliError::usage(format!(
            "Unknown command '{group}'. Run with --help for usage."
        ))),
        [group, action] => Err(CliError::usage(format!(
            "Unknown command '{group} {action}'. Run with --help for usage."
        ))),
        [group, ..] => Err(CliError::usage(format!(
            "Command '{group}' requires a subcommand. Run with --help for usage."
        ))),
    }
}

fn runtime_status(context: &CommandContext) -> Result<Outcome, CliError> {
    let discovery = runtime::discover(&context.roots, context.api_port);
    if let Discovery::Unverified { code } = &discovery {
        return Err(CliError::new(
            EXIT_CONFLICT,
            code,
            "The shared runtime identity could not be verified.",
        ));
    }
    let payload = runtime::status_payload(&discovery);
    Ok(Outcome::new(payload.clone(), render_status(&payload)))
}

fn runtime_start(context: &CommandContext) -> Result<Outcome, CliError> {
    let outcome =
        crate::supervisor::start_runtime(&context.roots, context.api_port, context.start_deadline)?;
    let mut payload = runtime::status_payload(&outcome.discovery);
    payload["spawned"] = Value::Bool(outcome.spawned);
    let heading = if outcome.spawned {
        "Runtime ready (started by this command)."
    } else {
        "Runtime ready (already running)."
    };
    let text = format!("{heading}\n{}", render_status(&payload));
    Ok(Outcome::new(payload, text))
}

fn runtime_stop(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let expected = parsed.option("runtime-id");
    if let Some(value) = &expected {
        if !http::is_runtime_id(value) {
            return Err(CliError::usage(
                "Option --runtime-id must be a runtime ID published by 'runtime status'.",
            ));
        }
    }
    let payload = crate::supervisor::stop_runtime(
        &context.roots,
        context.api_port,
        expected.as_deref(),
        context.stop_deadline,
    )?;
    let requested = payload
        .get("requested")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let heading = if requested {
        "Runtime stopped (stop requested by this command)."
    } else {
        "Runtime stopped."
    };
    let text = format!("{heading}\n{}", render_status(&payload));
    Ok(Outcome::new(payload, text))
}

/// Require a verified ready runtime for a business command.
pub(crate) fn require_ready(context: &CommandContext) -> Result<(), CliError> {
    match runtime::discover(&context.roots, context.api_port) {
        Discovery::Ready(_) => Ok(()),
        Discovery::Stopped { .. } => Err(CliError::new(
            EXIT_NOT_READY,
            "RUNTIME_STOPPED",
            "The local runtime is stopped; this command needs it.",
        )
        .with_guidance("Run 'projecta runtime start' to start it.")),
        Discovery::Starting(_) => Err(CliError::new(
            EXIT_NOT_READY,
            "RUNTIME_NOT_READY",
            "The local runtime is still starting.",
        )
        .with_guidance("Retry shortly, or check 'projecta runtime status'.")),
        Discovery::Degraded { code, .. } => Err(CliError::new(
            EXIT_NOT_READY,
            &code,
            "The local runtime is running but not ready.",
        )
        .with_guidance("Check 'projecta runtime status' for the reported failure.")),
        Discovery::Failed { code, .. } | Discovery::ShutdownFailed { code, .. } => {
            Err(CliError::new(
                EXIT_NOT_READY,
                &code,
                "The local runtime is not ready.",
            )
            .with_guidance(
                "Run 'projecta runtime stop', fix the reported failure, then 'projecta runtime start'.",
            ))
        }
        Discovery::Unverified { code } => Err(CliError::new(
            EXIT_CONFLICT,
            &code,
            "The shared runtime identity could not be verified.",
        )),
    }
}

pub(crate) struct ApiSuccess {
    pub(crate) body: Value,
    pub(crate) request_id: Option<String>,
    pub(crate) operation_id: Option<String>,
    pub(crate) status: u16,
}

pub(crate) fn api_error_from_response(response: &http::ApiResponse) -> CliError {
    let document: Option<Value> = serde_json::from_slice(&response.body).ok();
    let code = document
        .as_ref()
        .and_then(|value| value.get("code"))
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty() && code.len() <= 64)
        .map(str::to_string)
        .unwrap_or_else(|| format!("API_HTTP_{}", response.status));
    let message = document
        .as_ref()
        .and_then(|value| {
            value
                .get("detail")
                .and_then(Value::as_str)
                .or_else(|| value.get("title").and_then(Value::as_str))
        })
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("The API request failed with status {}.", response.status));
    let request_id = response.header("X-Request-Id").or_else(|| {
        document
            .as_ref()
            .and_then(|value| value.get("requestId"))
            .and_then(Value::as_str)
            .map(str::to_string)
    });
    CliError::new(exit_for_api(response.status, &code), &code, message).with_correlation(
        request_id,
        response.header("X-Operation-Id"),
        Some(response.status),
    )
}

pub(crate) fn api_get(
    context: &CommandContext,
    path: &str,
    headers: &[(&str, &str)],
) -> Result<ApiSuccess, CliError> {
    api_request(context, "GET", path, headers, None)
}

/// One API call with an optional JSON body. Any 2xx status is success (the
/// API uses 201 for a fresh create and 200 for an idempotent replay); the
/// status travels back so callers can tell the two apart.
pub(crate) fn api_request(
    context: &CommandContext,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
) -> Result<ApiSuccess, CliError> {
    let bytes = body.map(serde_json::to_vec).transpose().map_err(|error| {
        CliError::new(
            EXIT_UNEXPECTED,
            "API_REQUEST_FAILED",
            format!("Could not serialize the request body: {error}"),
        )
    })?;
    let response = http::request_with_body(
        context.api_port,
        method,
        path,
        headers,
        bytes.as_deref(),
        Duration::from_secs(30),
    )
    .map_err(|error| match error {
        http::HttpError::ConnectRefused => CliError::new(
            EXIT_NOT_READY,
            "RUNTIME_UNAVAILABLE",
            "The local API listener refused the connection.",
        )
        .with_guidance("Run 'projecta runtime start' to start it."),
        http::HttpError::Timeout => CliError::new(
            EXIT_UNEXPECTED,
            "API_REQUEST_TIMEOUT",
            "The local API request timed out.",
        ),
        http::HttpError::TooLarge => CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            "The local API response exceeded the size limit.",
        ),
        other => CliError::new(EXIT_UNEXPECTED, "API_REQUEST_FAILED", other.describe()),
    })?;
    if (200..300).contains(&response.status) {
        let body: Value = if response.body.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&response.body).map_err(|_| {
                CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The local API returned a successful response that was not JSON.",
                )
            })?
        };
        let request_id = response.header("X-Request-Id").or_else(|| {
            body.get("requestId")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        return Ok(ApiSuccess {
            body,
            request_id,
            operation_id: response.header("X-Operation-Id"),
            status: response.status,
        });
    }
    Err(api_error_from_response(&response))
}

fn project_list(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let limit = match parsed.option("limit") {
        Some(raw) => {
            let value: u32 = raw
                .parse()
                .map_err(|_| CliError::usage("Option --limit must be a number from 1 to 100."))?;
            if !(1..=100).contains(&value) {
                return Err(CliError::usage(
                    "Option --limit must be a number from 1 to 100.",
                ));
            }
            value
        }
        None => 100,
    };
    require_ready(context)?;
    let success = api_get(context, &format!("/v1/projects?limit={limit}"), &[])?;
    let text = render_catalog(&success.body);
    Ok(Outcome::new(success.body, text).with_correlation(success.request_id, success.operation_id))
}

pub(crate) fn header_safe(value: &str) -> bool {
    !value.is_empty()
        && value.is_ascii()
        && value
            .chars()
            .all(|ch| !ch.is_control() && !ch.is_whitespace())
        && value.len() <= 128
}

/// Resolve the catalog revision binding one opaque handle: the caller's
/// revision when supplied, otherwise the current catalog's revision.
pub(crate) fn resolve_revision(
    context: &CommandContext,
    handle: &str,
    explicit: Option<String>,
) -> Result<String, CliError> {
    if let Some(revision) = explicit {
        if !header_safe(&revision) {
            return Err(CliError::usage(
                "Option --catalog-revision must be printable ASCII without spaces.",
            ));
        }
        return Ok(revision);
    }
    let catalog = api_get(context, "/v1/projects?limit=100", &[])?;
    let revision = catalog
        .body
        .get("catalogRevision")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                "The project catalog response carried no catalog revision.",
            )
        })?
        .to_string();
    let known = catalog
        .body
        .get("projects")
        .and_then(Value::as_array)
        .is_some_and(|projects| {
            projects
                .iter()
                .any(|item| item.get("handle").and_then(Value::as_str) == Some(handle))
        });
    if !known {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "PROJECT_NOT_FOUND",
            "Project not found in the current catalog.",
        )
        .with_correlation(catalog.request_id, catalog.operation_id, None));
    }
    Ok(revision)
}

/// Bind one project for a scoped command: the `--project` handle (or an
/// input-DTO handle when the flag is absent), a verified-ready runtime, and
/// the catalog revision that handle was read from.
pub(crate) fn scoped_project(
    parsed: &ParsedArgs,
    context: &CommandContext,
    input_handle: Option<String>,
    input_revision: Option<String>,
) -> Result<(String, String), CliError> {
    let handle = parsed
        .option("project")
        .filter(|value| !value.is_empty())
        .or(input_handle)
        .ok_or_else(|| {
            CliError::usage(
                "Option --project <handle> is required; run 'projecta project list' to see handles.",
            )
        })?;
    if !header_safe(&handle) {
        return Err(CliError::usage(
            "Option --project must be printable ASCII without spaces.",
        ));
    }
    require_ready(context)?;
    let explicit = parsed.option("catalog-revision").or(input_revision);
    let revision = resolve_revision(context, &handle, explicit)?;
    Ok((handle, revision))
}

/// The `--limit` value shared by bounded list commands (1..=100).
pub(crate) fn parse_limit(parsed: &ParsedArgs) -> Result<u32, CliError> {
    match parsed.option("limit") {
        Some(raw) => {
            let value: u32 = raw
                .parse()
                .map_err(|_| CliError::usage("Option --limit must be a number from 1 to 100."))?;
            if !(1..=100).contains(&value) {
                return Err(CliError::usage(
                    "Option --limit must be a number from 1 to 100.",
                ));
            }
            Ok(value)
        }
        None => Ok(100),
    }
}

fn project_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    overview: bool,
) -> Result<Outcome, CliError> {
    let handle = parsed
        .option("project")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            CliError::usage(
            "Option --project <handle> is required; run 'projecta project list' to see handles.",
        )
        })?;
    if !header_safe(&handle) {
        return Err(CliError::usage(
            "Option --project must be printable ASCII without spaces.",
        ));
    }
    require_ready(context)?;
    let revision = resolve_revision(context, &handle, parsed.option("catalog-revision"))?;
    let encoded = http::encode_path_segment(&handle);
    let path = if overview {
        format!("/v1/projects/{encoded}/overview")
    } else {
        format!("/v1/projects/{encoded}")
    };
    let success = api_get(
        context,
        &path,
        &[
            ("X-Projecta-Scoped-Handle", handle.as_str()),
            ("X-Projecta-Scoped-Catalog-Revision", revision.as_str()),
        ],
    )?;
    let text = if overview {
        render_overview(&success.body)
    } else {
        render_project(&success.body)
    };
    Ok(Outcome::new(success.body, text).with_correlation(success.request_id, success.operation_id))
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

fn render_status(payload: &Value) -> String {
    let state = payload
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let mut lines = vec![format!("Runtime: {state}")];
    if let Some(runtime_id) = payload.get("runtimeId").and_then(Value::as_str) {
        lines.push(format!("Runtime ID: {runtime_id}"));
    }
    if let Some(pid) = payload.get("managerPid").and_then(Value::as_u64) {
        lines.push(format!("Manager PID: {pid}"));
    }
    if let Some(version) = payload.get("packageVersion").and_then(Value::as_str) {
        lines.push(format!("Package version: {version}"));
    }
    if let Some(url) = payload.get("url").and_then(Value::as_str) {
        lines.push(format!("URL: {url}"));
    }
    if let Some(services) = payload.get("services").and_then(Value::as_object) {
        if !services.is_empty() {
            let mut names: Vec<&String> = services.keys().collect();
            names.sort();
            let parts: Vec<String> = names
                .iter()
                .map(|name| format!("{name} {}", value_text(&services[*name])))
                .collect();
            lines.push(format!("Services: {}", parts.join(", ")));
        }
    }
    if let Some(code) = payload.get("code").and_then(Value::as_str) {
        lines.push(format!("Code: {code}"));
    }
    if payload.get("staleStatus").and_then(Value::as_bool) == Some(true) {
        lines.push("Stale status: a published record has no live runtime lock.".to_string());
    }
    if let Some(guidance) = payload.get("guidance").and_then(Value::as_str) {
        lines.push(guidance.to_string());
    }
    lines.join("\n")
}

fn project_item(body: &Value) -> &Value {
    body.get("project").unwrap_or(body)
}

fn render_project_head(item: &Value, lines: &mut Vec<String>) {
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("(unnamed)");
    let handle = item.get("handle").and_then(Value::as_str).unwrap_or("-");
    lines.push(format!("{name} [{handle}]"));
    let mut facts = Vec::new();
    for key in ["status", "health"] {
        if let Some(value) = item.get(key).and_then(Value::as_str) {
            facts.push(value.to_string());
        }
    }
    if let Some(freshness) = item.get("freshness").and_then(Value::as_str) {
        facts.push(format!("freshness: {freshness}"));
    } else if let Some(freshness) = item.get("freshness") {
        if let Some(state) = freshness.get("state").and_then(Value::as_str) {
            facts.push(format!("freshness: {state}"));
        }
    }
    if !facts.is_empty() {
        lines.push(format!("  {}", facts.join(", ")));
    }
    if let Some(summary) = item.get("summary").and_then(Value::as_str) {
        if !summary.is_empty() {
            lines.push(format!("  {summary}"));
        }
    }
    if let Some(counts) = item.get("counts").and_then(Value::as_object) {
        let parts: Vec<String> = counts
            .iter()
            .map(|(key, value)| format!("{key} {}", value_text(value)))
            .collect();
        if !parts.is_empty() {
            lines.push(format!("  Counts: {}", parts.join(", ")));
        }
    }
}

fn render_catalog(body: &Value) -> String {
    let projects = body
        .get("projects")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lines = Vec::new();
    if projects.is_empty() {
        lines.push("No projects in the catalog.".to_string());
    } else {
        lines.push(format!("Projects ({}):", projects.len()));
        for item in &projects {
            let mut item_lines = Vec::new();
            render_project_head(item, &mut item_lines);
            for line in item_lines {
                lines.push(format!("  {line}"));
            }
        }
    }
    if let Some(revision) = body.get("catalogRevision").and_then(Value::as_str) {
        lines.push(format!("Catalog revision: {revision}"));
    }
    if let Some(cursor) = body.get("nextCursor").and_then(Value::as_str) {
        lines.push(format!("Next cursor: {cursor}"));
        lines.push("More projects exist beyond this page; raise --limit (max 100).".to_string());
    }
    lines.join("\n")
}

fn render_project(body: &Value) -> String {
    let mut lines = Vec::new();
    render_project_head(project_item(body), &mut lines);
    lines.join("\n")
}

fn render_overview(body: &Value) -> String {
    let mut lines = Vec::new();
    render_project_head(body, &mut lines);
    for section in [
        "currentRequirements",
        "openQuestions",
        "tasks",
        "blockers",
        "risks",
        "recentNotes",
        "pendingCandidates",
    ] {
        if let Some(items) = body.get(section).and_then(Value::as_array) {
            lines.push(format!("  {section}: {}", items.len()));
            for item in items {
                if let Some(object) = item.as_object() {
                    // Prefer a human label when the API provides one.
                    let label = ["title", "name", "text", "summary"]
                        .iter()
                        .find_map(|key| object.get(*key).and_then(Value::as_str))
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            object
                                .values()
                                .filter_map(Value::as_str)
                                .next()
                                .unwrap_or_default()
                                .to_string()
                        });
                    if !label.is_empty() {
                        lines.push(format!("    - {label}"));
                    }
                }
            }
        }
    }
    if let Some(coverage) = body.get("evidenceCoverage").and_then(Value::as_object) {
        let parts: Vec<String> = coverage
            .iter()
            .map(|(key, value)| format!("{key} {}", value_text(value)))
            .collect();
        if !parts.is_empty() {
            lines.push(format!("  evidenceCoverage: {}", parts.join(", ")));
        }
    }
    lines.join("\n")
}

/// One-line JSON result for `--version`/`--help` under `--format json`.
#[must_use]
pub fn meta_outcome(result: Value, text: impl Into<String>) -> Outcome {
    Outcome::new(result, text)
}

pub fn version_result() -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "schemaVersion": crate::envelope::SCHEMA_VERSION,
    })
}
