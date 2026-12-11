//! Machine-readable output envelope and the scripted exit-code taxonomy.
//!
//! In JSON mode stdout carries exactly one compact JSON document (UTF-8, no
//! BOM) on success and on failure. Diagnostics never enter stdout; text mode
//! sends its single failure line to stderr instead.

use serde_json::{json, Value};

/// Envelope schema version emitted as `schemaVersion`.
pub const SCHEMA_VERSION: u32 = 1;

pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_NOT_READY: i32 = 3;
pub const EXIT_CONFLICT: i32 = 4;
pub const EXIT_ACCESS: i32 = 5;
pub const EXIT_STALE: i32 = 6;
pub const EXIT_DOMAIN: i32 = 7;
pub const EXIT_UNEXPECTED: i32 = 8;

/// One refused command outcome, carrying the taxonomy class it maps to.
#[derive(Debug, Clone)]
pub struct CliError {
    pub code: Box<str>,
    pub message: Box<str>,
    pub exit: i32,
    pub guidance: Option<String>,
    pub request_id: Option<String>,
    pub operation_id: Option<String>,
    pub http_status: Option<u16>,
}

impl CliError {
    #[must_use]
    pub fn new(exit: i32, code: &str, message: impl Into<String>) -> Self {
        Self {
            code: Box::from(code),
            message: message.into().into_boxed_str(),
            exit,
            guidance: None,
            request_id: None,
            operation_id: None,
            http_status: None,
        }
    }

    #[must_use]
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(EXIT_USAGE, "USAGE_ERROR", message)
    }

    #[must_use]
    pub fn with_guidance(mut self, guidance: impl Into<String>) -> Self {
        self.guidance = Some(guidance.into());
        self
    }

    #[must_use]
    pub fn with_correlation(
        mut self,
        request_id: Option<String>,
        operation_id: Option<String>,
        http_status: Option<u16>,
    ) -> Self {
        self.request_id = request_id;
        self.operation_id = operation_id;
        self.http_status = http_status;
        self
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for CliError {}

/// Successful command outcome before rendering.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub result: Value,
    pub text: String,
    pub request_id: Option<String>,
    pub operation_id: Option<String>,
}

impl Outcome {
    #[must_use]
    pub fn new(result: Value, text: impl Into<String>) -> Self {
        Self {
            result,
            text: text.into(),
            request_id: None,
            operation_id: None,
        }
    }

    #[must_use]
    pub fn with_correlation(
        mut self,
        request_id: Option<String>,
        operation_id: Option<String>,
    ) -> Self {
        self.request_id = request_id;
        self.operation_id = operation_id;
        self
    }
}

/// Render the success envelope as one compact JSON line.
#[must_use]
pub fn success_document(command: &str, outcome: &Outcome) -> String {
    serde_json::to_string(&json!({
        "schemaVersion": SCHEMA_VERSION,
        "command": command,
        "ok": true,
        "result": outcome.result,
        "requestId": outcome.request_id,
        "operationId": outcome.operation_id,
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

/// Render the failure envelope as one compact JSON line.
#[must_use]
pub fn error_document(command: &str, error: &CliError) -> String {
    let mut error_value = json!({
        "code": error.code,
        "message": error.message,
        "exitCode": error.exit,
    });
    if let Some(guidance) = &error.guidance {
        error_value["guidance"] = Value::String(guidance.clone());
    }
    if let Some(status) = error.http_status {
        error_value["status"] = Value::from(status);
    }
    serde_json::to_string(&json!({
        "schemaVersion": SCHEMA_VERSION,
        "command": command,
        "ok": false,
        "error": error_value,
        "requestId": error.request_id,
        "operationId": error.operation_id,
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

/// Map an API problem (HTTP status plus finite code) onto the exit taxonomy.
#[must_use]
pub fn exit_for_api(status: u16, code: &str) -> i32 {
    match code {
        "PROJECT_SCOPE_STALE"
        | "PROJECT_SELECTION_STALE"
        | "NOTE_DRAFT_CONFLICT"
        | "REVIEW_RECEIPT_STALE"
        | "REVIEW_RECEIPT_CONFLICT"
        | "STALE_PROJECTION"
        | "GRAPH_PROJECTION_STALE"
        | "IDEMPOTENCY_KEY_REUSED"
        | "CONNECTOR_STALE"
        | "CONNECTOR_CONFLICT"
        | "CONNECTOR_DISABLED" => return EXIT_STALE,
        "IMPORT_PACKAGE_INVALID" => return EXIT_DOMAIN,
        "LOOPBACK_BOUNDARY_REJECTED" => return EXIT_ACCESS,
        _ => {}
    }
    if code.ends_with("_NOT_FOUND") {
        return EXIT_DOMAIN;
    }
    match status {
        401 | 403 => EXIT_ACCESS,
        404 => EXIT_DOMAIN,
        400 | 422 => EXIT_DOMAIN,
        409 | 412 | 428 => EXIT_STALE,
        500..=599 => EXIT_UNEXPECTED,
        400..=499 => EXIT_DOMAIN,
        _ => EXIT_UNEXPECTED,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        error_document, exit_for_api, success_document, CliError, Outcome, EXIT_ACCESS,
        EXIT_DOMAIN, EXIT_NOT_READY, EXIT_STALE, EXIT_UNEXPECTED,
    };
    use serde_json::json;

    #[test]
    fn api_problems_map_to_the_documented_exit_classes() {
        assert_eq!(exit_for_api(409, "PROJECT_SCOPE_STALE"), EXIT_STALE);
        assert_eq!(exit_for_api(400, "STALE_PROJECTION"), EXIT_STALE);
        assert_eq!(exit_for_api(403, "LOOPBACK_BOUNDARY_REJECTED"), EXIT_ACCESS);
        assert_eq!(exit_for_api(404, "PROJECT_NOT_FOUND"), EXIT_DOMAIN);
        assert_eq!(exit_for_api(404, "NOTE_NOT_FOUND"), EXIT_DOMAIN);
        assert_eq!(exit_for_api(422, "VALIDATION_ERROR"), EXIT_DOMAIN);
        assert_eq!(
            exit_for_api(503, "PROJECT_CATALOG_UNAVAILABLE"),
            EXIT_UNEXPECTED
        );
        assert_eq!(exit_for_api(500, "INTERNAL_ERROR"), EXIT_UNEXPECTED);
    }

    #[test]
    fn success_document_is_one_parseable_line_without_result_loss() {
        let outcome = Outcome::new(
            json!({"projects": [], "name": "Dự án Việt"}),
            "text rendering is not part of the JSON document",
        )
        .with_correlation(Some("req-1".to_string()), Some("op-2".to_string()));
        let document = success_document("project list", &outcome);
        assert!(!document.contains('\n'));
        let parsed: serde_json::Value = serde_json::from_str(&document).expect("valid JSON");
        assert_eq!(parsed["schemaVersion"], 1);
        assert_eq!(parsed["ok"], true);
        assert_eq!(parsed["result"]["name"], "Dự án Việt");
        assert_eq!(parsed["requestId"], "req-1");
        assert_eq!(parsed["operationId"], "op-2");
    }

    #[test]
    fn error_document_carries_code_message_and_exit_code() {
        let error = CliError::new(EXIT_NOT_READY, "RUNTIME_STOPPED", "The runtime is stopped.")
            .with_guidance("Run 'projecta runtime start' to start it.");
        let document = error_document("project list", &error);
        let parsed: serde_json::Value = serde_json::from_str(&document).expect("valid JSON");
        assert_eq!(parsed["ok"], false);
        assert_eq!(parsed["error"]["code"], "RUNTIME_STOPPED");
        assert_eq!(parsed["error"]["exitCode"], EXIT_NOT_READY);
        assert_eq!(parsed["requestId"], serde_json::Value::Null);
        assert!(parsed.get("result").is_none());
    }
}
