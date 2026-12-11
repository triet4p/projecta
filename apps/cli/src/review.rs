//! Review commands against the shared local runtime.
//!
//! The surface is source-first: list, show, and validate read the
//! candidate, its source version, and its validation state before any
//! decision is offered. A decision command re-reads that detail in the
//! same invocation, derives the receipt payload the server expects from
//! it, refuses stale or ineligible work before writing anything, and
//! only then posts the explicit decision. Approval records a receipt
//! whose materialization stays blocked; nothing here creates an
//! asserted or inferred graph write, and review content is never
//! persisted by this client outside the server's receipt store.

use serde_json::{json, Map, Value};

use crate::args::ParsedArgs;
use crate::commands::{api_request, parse_limit, ApiSuccess, CommandContext};
use crate::envelope::{CliError, Outcome, EXIT_DOMAIN, EXIT_STALE, EXIT_UNEXPECTED};
use crate::http;
use crate::notes::{
    api_get_scoped, check_handle, extract_dto, idempotency_key, outcome, scoped, scoped_headers,
    Dto,
};

const SCOPED_OPTIONS: &[&str] = &["project", "catalog-revision"];
const LIST_OPTIONS: &[&str] = &["project", "catalog-revision", "limit", "status"];
const DECISION_FIELDS: &[&str] = &[
    "candidateRevision",
    "expectedCandidateRevision",
    "sourceVersionId",
    "sourceVersionRevision",
    "anchorQuoteDigest",
    "evidenceDigest",
    "constrainedContractVersion",
    "previousDecisionDigest",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Approve,
    Reject,
    Abstain,
}

impl Decision {
    fn label(self) -> &'static str {
        match self {
            Decision::Approve => "approve",
            Decision::Reject => "reject",
            Decision::Abstain => "abstain",
        }
    }

    fn endpoint(self, manual: bool) -> &'static str {
        match (self, manual) {
            (Decision::Approve, _) => "manual-approvals",
            (Decision::Reject, _) => "manual-rejections",
            (Decision::Abstain, _) => "abstentions",
        }
    }
}

pub fn dispatch_review(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    let is_group = |word: &str| matches!(word, "review" | "reviews");
    match words.as_slice() {
        [group, "list"] if is_group(group) => review_list(parsed, context),
        [group, "show", handle] if is_group(group) => review_show(parsed, context, handle),
        [group, "validate", handle] if is_group(group) => review_validate(parsed, context, handle),
        [group, "approve", handle] if is_group(group) => {
            review_decision(parsed, context, handle, Decision::Approve)
        }
        [group, "reject", handle] if is_group(group) => {
            review_decision(parsed, context, handle, Decision::Reject)
        }
        [group, "abstain", handle] if is_group(group) => {
            review_decision(parsed, context, handle, Decision::Abstain)
        }
        [group, ..] if is_group(group) => Err(CliError::usage(format!(
            "Unknown command '{}'. Run with --help for usage.",
            words.join(" ")
        ))),
        _ => Err(CliError::usage(
            "Unknown review command. Run with --help for usage.",
        )),
    }
}

fn candidates_path(handle: &str) -> String {
    format!(
        "/v1/projects/{}/candidates",
        http::encode_path_segment(handle)
    )
}

fn candidate_path(handle: &str, candidate: &str) -> String {
    format!(
        "{}/{}",
        candidates_path(handle),
        http::encode_path_segment(candidate)
    )
}

fn detail_path(handle: &str, candidate: &str) -> String {
    format!("{}/review-detail", candidate_path(handle, candidate))
}

fn text_field(value: &Value, name: &str) -> Option<String> {
    match value.get(name) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

fn int_field(value: &Value, name: &str) -> Option<i64> {
    match value.get(name) {
        Some(Value::Number(number)) => number.as_i64(),
        Some(Value::String(text)) => text.parse().ok(),
        _ => None,
    }
}

fn fetch_detail(
    context: &CommandContext,
    handle: &str,
    revision: &str,
    candidate: &str,
) -> Result<ApiSuccess, CliError> {
    api_get_scoped(context, &detail_path(handle, candidate), handle, revision)
}

fn scoped_dto(
    parsed: &ParsedArgs,
    context: &CommandContext,
    dto: Option<&Dto>,
) -> Result<(String, String), CliError> {
    scoped(parsed, context, dto)
}

fn review_list(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(LIST_OPTIONS, "review list")?;
    let limit = parse_limit(parsed)?;
    let status = parsed
        .option("status")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "pending-review".to_string());
    if !matches!(status.as_str(), "pending-review" | "validated" | "all") {
        return Err(CliError::usage(
            "Option --status must be pending-review, validated, or all.",
        ));
    }
    let dto = extract_dto(parsed, false, "review list")?;
    let (handle, revision) = scoped_dto(parsed, context, dto.as_ref())?;
    let path = format!("{}?status={status}&limit={limit}", candidates_path(&handle));
    let success = api_get_scoped(context, &path, &handle, &revision)?;
    let text = render_candidate_list(&success.body);
    Ok(outcome(success, text))
}

fn review_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    candidate: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "review show")?;
    check_handle(candidate, "candidate")?;
    let dto = extract_dto(parsed, false, "review show")?;
    let (handle, revision) = scoped_dto(parsed, context, dto.as_ref())?;
    let success = fetch_detail(context, &handle, &revision, candidate)?;
    let text = render_detail(&success.body);
    Ok(outcome(success, text))
}

fn post_validation(
    context: &CommandContext,
    handle: &str,
    revision: &str,
    candidate: &str,
) -> Result<ApiSuccess, CliError> {
    let path = format!("{}/validations", candidate_path(handle, candidate));
    api_request(
        context,
        "POST",
        &path,
        &scoped_headers(handle, revision),
        None,
    )
}

fn review_validate(
    parsed: &ParsedArgs,
    context: &CommandContext,
    candidate: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "review validate")?;
    check_handle(candidate, "candidate")?;
    let dto = extract_dto(parsed, false, "review validate")?;
    let (handle, revision) = scoped_dto(parsed, context, dto.as_ref())?;
    let success = post_validation(context, &handle, &revision, candidate)?;
    let text = render_validation(&success.body);
    Ok(outcome(success, text))
}

fn rejection_reason(parsed: &ParsedArgs, dto: Option<&Dto>) -> Result<String, CliError> {
    let flag = parsed
        .option("reason")
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());
    let from_input = dto.and_then(|dto| text_field(&dto.body, "reason"));
    let reason = flag.or(from_input).ok_or_else(|| {
        CliError::usage(
            "review reject requires a reason: pass --reason <text> or a \"reason\" field in --input.",
        )
    })?;
    if reason.chars().count() > 4096 {
        return Err(CliError::usage(
            "Option --reason must be at most 4096 characters.",
        ));
    }
    Ok(reason)
}

fn values_match(expected: &Value, supplied: &Value) -> bool {
    match (expected, supplied) {
        (Value::Number(left), Value::Number(right)) => left == right,
        (Value::String(left), Value::String(right)) => left == right,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}

/// Refuse a caller-supplied decision field that no longer matches the
/// freshly read detail. Matching fields are accepted (the canonical
/// payload is still derived server-bound from the detail); a mismatch
/// is a stale decision and writes nothing.
fn check_supplied_fields(body: &Value, payload: &Map<String, Value>) -> Result<(), CliError> {
    let Some(object) = body.as_object() else {
        return Ok(());
    };
    for name in DECISION_FIELDS {
        if let Some(supplied) = object.get(*name) {
            let expected = payload.get(*name).cloned().unwrap_or(Value::Null);
            if !values_match(&expected, supplied) {
                return Err(CliError::new(
                    EXIT_STALE,
                    "REVIEW_RECEIPT_STALE",
                    format!(
                        "Input field {name} does not match the current candidate; nothing was recorded."
                    ),
                ));
            }
        }
    }
    Ok(())
}

struct DetailFacts {
    manual: bool,
    candidate_revision: i64,
    source_version_id: Option<String>,
    source_version_revision: i64,
    anchor_digest: Option<String>,
    evidence_digest: Option<String>,
    constrained_contract: Option<String>,
}

fn detail_facts(detail: &Value) -> DetailFacts {
    let source = detail.get("sourceVersion").cloned().unwrap_or(Value::Null);
    let evidence = detail.get("evidence").cloned().unwrap_or(Value::Null);
    let anchor_digest = evidence
        .get("highlights")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .and_then(|item| text_field(item, "quoteDigest"))
        .or_else(|| text_field(&evidence, "digest"));
    DetailFacts {
        manual: detail.get("manualCapture").is_some_and(Value::is_object),
        candidate_revision: int_field(detail, "candidateRevision").unwrap_or(0),
        source_version_id: text_field(&source, "sourceVersionId")
            .or_else(|| text_field(&source, "id")),
        source_version_revision: int_field(&source, "revision").unwrap_or(0),
        anchor_digest,
        evidence_digest: text_field(&evidence, "digest"),
        constrained_contract: text_field(detail, "constrainedContractVersion"),
    }
}

fn review_decision(
    parsed: &ParsedArgs,
    context: &CommandContext,
    candidate: &str,
    decision: Decision,
) -> Result<Outcome, CliError> {
    let allowed: &[&str] = if decision == Decision::Reject {
        &["project", "catalog-revision", "idempotency-key", "reason"]
    } else {
        &["project", "catalog-revision", "idempotency-key"]
    };
    parsed.reject_foreign_options(allowed, &format!("review {}", decision.label()))?;
    check_handle(candidate, "candidate")?;
    let dto = extract_dto(parsed, false, &format!("review {}", decision.label()))?;
    // Malformed decision input (a missing rejection reason) is refused
    // before any request is made.
    let reason = if decision == Decision::Reject {
        Some(rejection_reason(parsed, dto.as_ref())?)
    } else {
        None
    };
    let key = idempotency_key(parsed, dto.as_ref())?;
    let (handle, revision) = scoped_dto(parsed, context, dto.as_ref())?;

    // Source-first: the decision payload is derived from this fresh
    // detail read, never from caller-supplied digests alone.
    let detail_success = fetch_detail(context, &handle, &revision, candidate)?;
    let detail = &detail_success.body;
    let correlation = (
        detail_success.request_id.clone(),
        detail_success.operation_id.clone(),
    );
    if let Some(project_handle) = text_field(detail, "projectHandle") {
        if project_handle != handle {
            return Err(CliError::new(
                EXIT_DOMAIN,
                "RESOURCE_NOT_FOUND",
                "The candidate is not visible in this project; nothing was recorded.",
            )
            .with_correlation(correlation.0, correlation.1, None));
        }
    }
    if detail.get("stale").and_then(Value::as_bool) == Some(true) {
        return Err(CliError::new(
            EXIT_STALE,
            "REVIEW_RECEIPT_STALE",
            "The candidate source revision is stale; nothing was recorded.",
        )
        .with_correlation(correlation.0, correlation.1, None));
    }
    if detail.get("quarantined").and_then(Value::as_bool) == Some(true) {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "REVIEW_QUARANTINED",
            "The candidate is quarantined; no decision can be recorded.",
        )
        .with_correlation(correlation.0, correlation.1, None));
    }

    let facts = detail_facts(detail);
    // Eligibility follows the implemented review surface: approval and
    // rejection receipts exist for manual Note candidates. A
    // non-manual candidate has no receipt-backed approval or rejection
    // (the desktop confirm/reject operations are core decisions, and
    // confirming one would materialize an assertion), so those
    // commands refuse it explicitly instead of writing anything.
    // Abstention is receipt-backed for both candidate kinds.
    if decision == Decision::Approve && !facts.manual {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "REVIEW_APPROVAL_INELIGIBLE",
            "Only a manual Note candidate can receive an approval receipt; nothing was recorded.",
        )
        .with_correlation(correlation.0, correlation.1, None));
    }
    if decision == Decision::Reject && !facts.manual {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "REVIEW_REJECTION_INELIGIBLE",
            "Only a manual Note candidate can receive a rejection receipt; nothing was recorded.",
        )
        .with_correlation(correlation.0, correlation.1, None));
    }
    let source_complete = facts.source_version_id.is_some()
        && facts.source_version_revision >= 1
        && facts.candidate_revision >= 1;
    if !source_complete || (facts.manual && facts.anchor_digest.is_none()) {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "REVIEW_SOURCE_INCOMPLETE",
            "The candidate detail carries no complete source version; nothing was recorded.",
        )
        .with_correlation(correlation.0, correlation.1, None));
    }

    let mut payload = json!({
        "candidateRevision": facts.candidate_revision,
        "expectedCandidateRevision": 0,
        "sourceVersionId": facts.source_version_id.clone().unwrap_or_default(),
        "sourceVersionRevision": facts.source_version_revision,
    });
    match decision {
        Decision::Approve => {
            payload["anchorQuoteDigest"] =
                Value::String(facts.anchor_digest.clone().unwrap_or_default());
        }
        Decision::Reject => {
            payload["anchorQuoteDigest"] =
                Value::String(facts.anchor_digest.clone().unwrap_or_default());
            payload["reason"] = Value::String(reason.unwrap_or_default());
        }
        Decision::Abstain => {
            payload["constrainedContractVersion"] =
                Value::String(facts.constrained_contract.clone().unwrap_or_default());
            payload["evidenceDigest"] = match (facts.manual, &facts.anchor_digest) {
                (true, Some(digest)) => Value::String(digest.clone()),
                _ => facts
                    .evidence_digest
                    .clone()
                    .map(Value::String)
                    .unwrap_or(Value::Null),
            };
            payload["previousDecisionDigest"] = Value::Null;
        }
    }
    if let Some(dto) = &dto {
        check_supplied_fields(&dto.body, payload.as_object().expect("payload object"))?;
    }

    // Approval requires a conforming validation (the server also
    // refuses unvalidated manual candidates), and a non-manual
    // abstention is only offered after conforming validation — the
    // same surfaces the desktop review screen shows. Manual rejection
    // and abstention stay available without it, as in the desktop.
    let needs_validation =
        decision == Decision::Approve || (decision == Decision::Abstain && !facts.manual);
    if needs_validation {
        let validation = post_validation(context, &handle, &revision, candidate)?;
        match validation.body.get("conforms") {
            Some(Value::Bool(true)) => {}
            Some(Value::Bool(false)) => {
                return Err(CliError::new(
                    EXIT_DOMAIN,
                    "VALIDATION_FAILED",
                    "Validation did not conform; no receipt was recorded.",
                )
                .with_correlation(
                    validation.request_id,
                    validation.operation_id,
                    None,
                ));
            }
            _ => {
                return Err(CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The validation response carried no conforms result.",
                )
                .with_correlation(
                    validation.request_id,
                    validation.operation_id,
                    None,
                ));
            }
        }
    }

    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("Idempotency-Key", key.as_str()));
    let path = format!(
        "{}/{}",
        candidate_path(&handle, candidate),
        decision.endpoint(facts.manual)
    );
    let success = api_request(context, "POST", &path, &headers, Some(&payload))?;
    let text = render_decision(&success.body, decision);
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

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let cut: String = text.chars().take(limit).collect();
        format!("{cut}…")
    }
}

fn render_candidate_list(body: &Value) -> String {
    let mut lines = Vec::new();
    let candidates = body
        .get("candidates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    lines.push(format!("Candidates ({}):", candidates.len()));
    for item in &candidates {
        lines.push(format!(
            "- {} {} type={} validation={} lifecycle={}",
            value_text(item.get("handle").unwrap_or(&Value::Null)),
            value_text(item.get("label").unwrap_or(&Value::Null)),
            value_text(item.get("proposedType").unwrap_or(&Value::Null)),
            value_text(item.get("validationState").unwrap_or(&Value::Null)),
            value_text(item.get("lifecycleState").unwrap_or(&Value::Null)),
        ));
    }
    if body.get("stale").and_then(Value::as_bool) == Some(true) {
        lines.push("Source revision: stale".to_string());
    }
    lines.join("\n")
}

fn render_detail(body: &Value) -> String {
    let mut lines = Vec::new();
    let facts = detail_facts(body);
    lines.push(format!(
        "Candidate {} {}",
        value_text(body.get("itemHandle").unwrap_or(&Value::Null)),
        value_text(body.get("label").unwrap_or(&Value::Null))
    ));
    lines.push(format!(
        "Type: {}  Lifecycle: {}  Validation: {}",
        value_text(body.get("semanticType").unwrap_or(&Value::Null)),
        value_text(body.get("lifecycleState").unwrap_or(&Value::Null)),
        value_text(body.get("validationState").unwrap_or(&Value::Null))
    ));
    lines.push(format!(
        "Candidate revision: {}  Source version: {} rev {}",
        facts.candidate_revision,
        facts.source_version_id.as_deref().unwrap_or("-"),
        facts.source_version_revision
    ));
    lines.push(format!(
        "Contract: {}  Manual capture: {}",
        facts.constrained_contract.as_deref().unwrap_or("-"),
        if facts.manual { "yes" } else { "no" }
    ));
    let evidence = body.get("evidence").cloned().unwrap_or(Value::Null);
    lines.push(format!(
        "Evidence: {} digest={}",
        value_text(evidence.get("status").unwrap_or(&Value::Null)),
        facts.anchor_digest.as_deref().unwrap_or("-")
    ));
    if let Some(source_text) = text_field(body, "sourceText") {
        lines.push(format!("Source: {}", truncate(&source_text, 200)));
    }
    if body.get("stale").and_then(Value::as_bool) == Some(true) {
        lines.push("State: stale".to_string());
    }
    if body.get("quarantined").and_then(Value::as_bool) == Some(true) {
        lines.push("State: quarantined".to_string());
    }
    if let Some(receipt) = body.get("reviewReceipt") {
        lines.push(format!(
            "Receipt: {} digest={}",
            value_text(receipt.get("state").unwrap_or(&Value::Null)),
            value_text(receipt.get("receiptDigest").unwrap_or(&Value::Null))
        ));
    }
    lines.join("\n")
}

fn render_validation(body: &Value) -> String {
    let conforms = body
        .get("conforms")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let violations = body
        .get("violations")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let heading = if conforms {
        "Validation passed"
    } else {
        "Validation needs attention"
    };
    format!("{heading}: conforms={conforms} violations={violations}")
}

fn render_decision(body: &Value, decision: Decision) -> String {
    let outcome_text = text_field(body, "outcome").unwrap_or_else(|| "accepted".to_string());
    let verb = match decision {
        Decision::Approve => "Approval",
        Decision::Reject => "Rejection",
        Decision::Abstain => "Abstention",
    };
    let mut lines = Vec::new();
    lines.push(format!("{verb} receipt {outcome_text}."));
    if let Some(receipt) = body.get("receipt") {
        lines.push(format!(
            "Receipt {} digest={} decision={}",
            value_text(receipt.get("receiptId").unwrap_or(&Value::Null)),
            value_text(receipt.get("receiptDigest").unwrap_or(&Value::Null)),
            value_text(
                receipt
                    .get("decision")
                    .unwrap_or(body.get("decision").unwrap_or(&Value::Null))
            )
        ));
    }
    if text_field(body, "materializationState").as_deref() == Some("blocked") {
        lines.push(
            "Materialization: blocked (MATERIALIZATION_NOT_AUTHORIZED); no asserted or inferred write occurred."
                .to_string(),
        );
    } else {
        lines.push("No asserted or inferred write occurred.".to_string());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{detail_facts, values_match};
    use serde_json::json;

    #[test]
    fn supplied_numbers_match_only_when_equal() {
        assert!(values_match(&json!(2), &json!(2)));
        assert!(!values_match(&json!(2), &json!(3)));
        assert!(values_match(&json!(null), &json!(null)));
    }

    #[test]
    fn detail_facts_read_manual_anchor_first() {
        let detail = json!({
            "candidateRevision": 1,
            "sourceVersion": {"revision": 1, "sourceVersionId": "sv_x"},
            "constrainedContractVersion": "manual-entity-capture.v1",
            "manualCapture": {"mode": "human-authored-zero-model"},
            "evidence": {
                "digest": "sha256:anchor",
                "highlights": [{"quoteDigest": "sha256:anchor"}]
            }
        });
        let facts = detail_facts(&detail);
        assert!(facts.manual);
        assert_eq!(facts.anchor_digest.as_deref(), Some("sha256:anchor"));
        assert_eq!(facts.candidate_revision, 1);
    }
}
