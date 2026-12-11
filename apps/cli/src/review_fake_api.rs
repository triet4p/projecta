//! Fake review-store routes for the fixture runtime: project-scoped
//! candidates with source-first detail, validation, and receipt-backed
//! manual approval, rejection, and abstention. The semantics mirror
//! the server contracts the client depends on, including idempotent
//! replay, stale refusal, and no receipt on failed validation.
use crate::fake_runtime_tests::{problem, HANDLE_A, HANDLE_B, REVISION};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub(crate) const MANUAL_OK: &str = "candidate-h-manual-ok-0001";
pub(crate) const MANUAL_BAD: &str = "candidate-h-manual-bad-0002";
pub(crate) const MANUAL_STALE: &str = "candidate-h-manual-stale-0003";
pub(crate) const MANUAL_REJECT: &str = "candidate-h-manual-reject-0004";
pub(crate) const PLAIN_OK: &str = "candidate-h-plain-ok-0005";
pub(crate) const PLAIN_BAD: &str = "candidate-h-plain-bad-0006";
pub(crate) const MANUAL_B: &str = "candidate-h-manual-b-0007";

const SV_MANUAL: &str = "sv_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SV_PLAIN: &str = "sv_cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const ANCHOR_DIGEST: &str =
    "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const PLAIN_DIGEST: &str =
    "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

#[derive(Clone)]
struct Candidate {
    handle: &'static str,
    project: &'static str,
    manual: bool,
    label: &'static str,
    entity_type: &'static str,
    conforms: bool,
    stale: bool,
    candidate_revision: i64,
    source_version_id: &'static str,
    source_version_revision: i64,
    anchor_digest: &'static str,
    evidence_digest: &'static str,
    constrained: &'static str,
    validated: bool,
}

impl Candidate {
    fn validation_state(&self) -> &'static str {
        if self.validated {
            "validated"
        } else if self.conforms {
            "extracted"
        } else {
            "invalid"
        }
    }
}

struct Receipt {
    project: String,
    handle: String,
    decision: &'static str,
    idempotency_key: String,
    fingerprint: String,
    record: Value,
}

#[derive(Default)]
pub(crate) struct ReviewStore {
    candidates: HashMap<String, Candidate>,
    receipts: Vec<Receipt>,
    sequence: u64,
}

fn manual_candidate(
    handle: &'static str,
    project: &'static str,
    label: &'static str,
    conforms: bool,
    stale: bool,
) -> Candidate {
    Candidate {
        handle,
        project,
        manual: true,
        label,
        entity_type: "Task",
        conforms,
        stale,
        candidate_revision: 1,
        source_version_id: SV_MANUAL,
        source_version_revision: 1,
        anchor_digest: ANCHOR_DIGEST,
        evidence_digest: ANCHOR_DIGEST,
        constrained: "manual-entity-capture.v1",
        validated: false,
    }
}

fn plain_candidate(handle: &'static str, conforms: bool) -> Candidate {
    Candidate {
        handle,
        project: HANDLE_A,
        manual: false,
        label: "Yêu cầu xác nhận",
        entity_type: "Requirement",
        conforms,
        stale: false,
        candidate_revision: 2,
        source_version_id: SV_PLAIN,
        source_version_revision: 3,
        anchor_digest: PLAIN_DIGEST,
        evidence_digest: PLAIN_DIGEST,
        constrained: "constrained-relation.v1",
        validated: false,
    }
}

impl ReviewStore {
    fn seeded() -> Self {
        let mut candidates = HashMap::new();
        for candidate in [
            manual_candidate(MANUAL_OK, HANDLE_A, "Xác nhận địa chỉ 🚀", true, false),
            manual_candidate(MANUAL_BAD, HANDLE_A, "Việc hỏng span", false, false),
            manual_candidate(MANUAL_STALE, HANDLE_A, "Việc cũ", true, true),
            manual_candidate(MANUAL_REJECT, HANDLE_A, "Việc bị từ chối", true, false),
            plain_candidate(PLAIN_OK, true),
            plain_candidate(PLAIN_BAD, false),
            manual_candidate(MANUAL_B, HANDLE_B, "Việc ở B", true, false),
        ] {
            candidates.insert(
                format!("{}|{}", candidate.project, candidate.handle),
                candidate,
            );
        }
        Self {
            candidates,
            receipts: Vec::new(),
            sequence: 0,
        }
    }

    fn get(&mut self, project: &str, handle: &str) -> Option<&mut Candidate> {
        self.candidates.get_mut(&format!("{project}|{handle}"))
    }

    fn latest_receipt(&self, project: &str, handle: &str) -> Option<&Receipt> {
        self.receipts
            .iter()
            .rev()
            .find(|receipt| receipt.project == project && receipt.handle == handle)
    }

    fn receipt_state(&self, project: &str, handle: &str) -> (String, Value, i64, i64) {
        match self.latest_receipt(project, handle) {
            Some(receipt) => {
                let state = match receipt.decision {
                    "confirm" => "accepted",
                    "reject" => "rejected",
                    _ => "abstained",
                };
                (
                    state.to_string(),
                    receipt
                        .record
                        .get("receiptDigest")
                        .cloned()
                        .unwrap_or(Value::Null),
                    receipt
                        .record
                        .get("candidateRevision")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                    receipt
                        .record
                        .get("sourceVersionRevision")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                )
            }
            None => ("not-recorded".to_string(), Value::Null, 0, 0),
        }
    }

    fn record_receipt(
        &mut self,
        candidate: &Candidate,
        decision: &'static str,
        key: &str,
        body: &Value,
    ) -> Result<(u16, Value), (u16, Value)> {
        let fingerprint = body.to_string();
        if let Some(existing) = self.receipts.iter().find(|receipt| {
            receipt.project == candidate.project && receipt.handle == candidate.handle
        }) {
            if existing.idempotency_key == key && existing.fingerprint == fingerprint {
                let mut record = existing.record.clone();
                record["outcome"] = json!("replayed");
                return Ok((200, record));
            }
            if existing.idempotency_key == key {
                return Err(problem(
                    409,
                    "IDEMPOTENCY_KEY_REUSED",
                    "Idempotency conflict",
                    "The idempotency key was reused with a different payload.",
                ));
            }
            return Err(problem(
                409,
                "REVIEW_RECEIPT_CONFLICT",
                "Review receipt conflict",
                "A receipt already exists for this candidate.",
            ));
        }
        self.sequence += 1;
        let sequence = self.sequence;
        let hex = |seed: u64| format!("{seed:064x}");
        let record = json!({
            "contractVersion": "review-receipt.v1",
            "outcome": "accepted",
            "receiptId": format!("rr1_{}", hex(sequence * 7 + 1)),
            "projectDigest": format!("sha256:{}", hex(sequence * 11 + 2)),
            "actorDigest": format!("sha256:{}", hex(sequence * 13 + 3)),
            "authorizationDigest": format!("sha256:{}", hex(sequence * 17 + 4)),
            "itemKind": "entity",
            "itemHandleDigest": format!("sha256:{}", hex(sequence * 19 + 5)),
            "decision": decision,
            "candidateRevision": candidate.candidate_revision,
            "sourceVersionDigest": format!("sha256:{}", hex(sequence * 23 + 6)),
            "sourceVersionRevision": candidate.source_version_revision,
            "constrainedContractVersion": candidate.constrained,
            "evidenceDigest": candidate.evidence_digest,
            "previousDecisionDigest": null,
            "idempotencyDigest": format!("sha256:{}", hex(sequence * 29 + 7)),
            "sequence": sequence,
            "occurredAt": "2026-08-10T00:00:00Z",
            "receiptDigest": format!("sha256:{}", hex(sequence * 31 + 8)),
        });
        self.receipts.push(Receipt {
            project: candidate.project.to_string(),
            handle: candidate.handle.to_string(),
            decision,
            idempotency_key: key.to_string(),
            fingerprint,
            record: record.clone(),
        });
        Ok((201, record))
    }
}

fn scoped_problem(project: &str, headers: &HashMap<String, String>) -> Option<(u16, Value)> {
    let handle = headers.get("x-projecta-scoped-handle").map(String::as_str);
    let revision = headers
        .get("x-projecta-scoped-catalog-revision")
        .map(String::as_str);
    if handle != Some(project) {
        return Some(problem(
            409,
            "PROJECT_SCOPE_STALE",
            "Project scope stale",
            "Scoped handle does not match the project.",
        ));
    }
    if revision != Some(REVISION) {
        return Some(problem(
            409,
            "PROJECT_SCOPE_STALE",
            "Project scope stale",
            "Scoped catalog revision is stale.",
        ));
    }
    None
}

fn not_visible() -> (u16, Value) {
    problem(
        404,
        "RESOURCE_NOT_FOUND",
        "Not found",
        "The candidate is not visible in this project",
    )
}

fn stale_receipt() -> (u16, Value) {
    problem(
        409,
        "REVIEW_RECEIPT_STALE",
        "Review receipt stale",
        "The review source or candidate revision is stale",
    )
}

fn int_body(body: &Value, name: &str) -> Option<i64> {
    body.get(name).and_then(Value::as_i64)
}

fn str_body<'a>(body: &'a Value, name: &str) -> Option<&'a str> {
    body.get(name).and_then(Value::as_str)
}

fn manual_payload_matches(candidate: &Candidate, body: &Value) -> bool {
    int_body(body, "candidateRevision") == Some(candidate.candidate_revision)
        && int_body(body, "expectedCandidateRevision") == Some(0)
        && str_body(body, "sourceVersionId") == Some(candidate.source_version_id)
        && int_body(body, "sourceVersionRevision") == Some(1)
        && str_body(body, "anchorQuoteDigest") == Some(candidate.anchor_digest)
}

fn decision_response(
    store: &mut ReviewStore,
    candidate: &Candidate,
    decision: &'static str,
    body: &Value,
    headers: &HashMap<String, String>,
) -> (u16, Value) {
    let Some(key) = headers.get("idempotency-key") else {
        return problem(
            422,
            "INVALID_REQUEST",
            "Unprocessable",
            "Idempotency key required",
        );
    };
    match store.record_receipt(candidate, decision, key, body) {
        Ok((status, record)) => {
            let replayed = record.get("outcome").and_then(Value::as_str) == Some("replayed");
            let response_status = if replayed { 200 } else { status };
            let payload = match decision {
                "confirm" => json!({
                    "contractVersion": "manual-capture-approval.v1",
                    "requestId": "req-fake-review",
                    "outcome": record.get("outcome").cloned().unwrap_or(Value::Null),
                    "receipt": record,
                    "materializationState": "blocked",
                    "reasonCode": "MATERIALIZATION_NOT_AUTHORIZED",
                }),
                "reject" => json!({
                    "contractVersion": "manual-capture-decision.v1",
                    "requestId": "req-fake-review",
                    "decision": "rejected",
                    "outcome": record.get("outcome").cloned().unwrap_or(Value::Null),
                    "receipt": record,
                }),
                _ => json!({
                    "contractVersion": "review-receipt.v1",
                    "requestId": "req-fake-review",
                    "decision": "abstain",
                    "outcome": record.get("outcome").cloned().unwrap_or(Value::Null),
                    "receipt": record,
                }),
            };
            (response_status, payload)
        }
        Err(problem_value) => problem_value,
    }
}

fn detail_body(store: &ReviewStore, candidate: &Candidate) -> Value {
    let (state, digest, receipt_candidate_revision, receipt_source_revision) =
        store.receipt_state(candidate.project, candidate.handle);
    let quote = candidate.label;
    json!({
        "detailVersion": "review-workbench.v1",
        "requestId": "req-fake-review",
        "projectHandle": candidate.project,
        "itemHandle": candidate.handle,
        "projectScope": "selected",
        "sourceVersion": {
            "revision": candidate.source_version_revision,
            "sourceVersionId": candidate.source_version_id,
            "canonicalizationVersion": "fake-canonical.v1",
            "coordinateSystemVersion": "fake-coordinates.v1",
            "originalDigest": format!("sha256:{}", "e".repeat(64)),
            "canonicalDigest": format!("sha256:{}", "f".repeat(64)),
        },
        "candidateRevision": candidate.candidate_revision,
        "correctionRevision": 0,
        "corrections": null,
        "label": candidate.label,
        "semanticType": candidate.entity_type,
        "lifecycleState": "pending-review",
        "validationState": candidate.validation_state(),
        "constrainedContractVersion": candidate.constrained,
        "confidence": 0.9,
        "sourceText": quote,
        "proposed": {"label": candidate.label, "semanticType": candidate.entity_type},
        "evidence": {
            "status": "selected",
            "digest": candidate.evidence_digest,
            "highlights": [{
                "kind": "evidence",
                "startOffset": 0,
                "endOffset": quote.chars().count(),
                "quote": quote,
                "quoteDigest": candidate.anchor_digest,
            }],
        },
        "uncertaintyReasons": [],
        "stale": candidate.stale,
        "quarantined": false,
        "reviewReceipt": {
            "state": state,
            "receiptDigest": digest,
            "candidateRevision": if receipt_candidate_revision == 0 { candidate.candidate_revision } else { receipt_candidate_revision },
            "sourceVersionRevision": if receipt_source_revision == 0 { candidate.source_version_revision } else { receipt_source_revision },
        },
        "manualCapture": if candidate.manual {
            json!({"mode": "human-authored-zero-model", "entityHandle": "eh1_manual"})
        } else {
            Value::Null
        },
    })
}

pub(crate) fn fake_review_route(
    reviews: &Arc<Mutex<ReviewStore>>,
    method: &str,
    path: &str,
    headers: &HashMap<String, String>,
    body: &Value,
) -> Option<(u16, Value)> {
    let rest = path.strip_prefix("/v1/projects/")?;
    let mut segments = rest.split('/');
    let project = segments.next()?;
    if segments.next()? != "candidates" {
        return None;
    }
    let mut store = reviews.lock().expect("review store lock");
    if store.candidates.is_empty() && store.receipts.is_empty() {
        *store = ReviewStore::seeded();
    }
    if let Some(problem_value) = scoped_problem(project, headers) {
        return Some(problem_value);
    }
    let candidate_handle = segments.next();
    let tail = segments.next();
    match (method, candidate_handle, tail) {
        ("GET", None, None) => {
            let items: Vec<Value> = store
                .candidates
                .values()
                .filter(|candidate| candidate.project == project)
                .map(|candidate| {
                    json!({
                        "handle": candidate.handle,
                        "label": candidate.label,
                        "sourceExcerpt": candidate.label,
                        "proposedType": candidate.entity_type,
                        "proposedRelations": [],
                        "validationState": candidate.validation_state(),
                        "constrainedContractVersion": candidate.constrained,
                        "confidence": 0.9,
                        "lifecycleState": "pending-review",
                        "evidenceCount": 1,
                    })
                })
                .collect();
            Some((
                200,
                json!({
                    "requestId": "req-fake-review",
                    "projectHandle": project,
                    "sourceRevision": "source-r1",
                    "stale": false,
                    "candidates": items,
                    "hasMore": false,
                }),
            ))
        }
        ("GET", Some(handle), Some("review-detail")) => {
            let Some(candidate) = store.get(project, handle) else {
                return Some(not_visible());
            };
            // Clone the small record out so the borrow ends before responding.
            let candidate = candidate.clone();
            Some((200, detail_body(&store, &candidate)))
        }
        ("POST", Some(handle), Some("validations")) => {
            let Some(candidate) = store.get(project, handle) else {
                return Some(not_visible());
            };
            if candidate.conforms {
                candidate.validated = true;
            }
            let conforms = candidate.conforms;
            let violations = if conforms {
                json!([])
            } else {
                json!([{"code": "FAKE_VIOLATION", "message": "fixture does not conform"}])
            };
            Some((
                200,
                json!({
                    "requestId": "req-fake-review",
                    "candidateId": handle,
                    "conforms": conforms,
                    "violations": violations,
                    "validatedAt": "2026-08-10T00:00:00Z",
                    "correctionRevision": 0,
                    "correctionsValidated": true,
                }),
            ))
        }
        ("POST", Some(handle), Some("manual-approvals")) => {
            let Some(candidate) = store.get(project, handle) else {
                return Some(not_visible());
            };
            let candidate = candidate.clone();
            if !candidate.manual || !candidate.validated {
                return Some(problem(
                    409,
                    "MANUAL_CAPTURE_NOT_VALIDATED",
                    "Not validated",
                    "Validate this Note item before approval",
                ));
            }
            if !manual_payload_matches(&candidate, body) {
                return Some(stale_receipt());
            }
            Some(decision_response(
                &mut store, &candidate, "confirm", body, headers,
            ))
        }
        ("POST", Some(handle), Some("manual-rejections")) => {
            let Some(candidate) = store.get(project, handle) else {
                return Some(not_visible());
            };
            let candidate = candidate.clone();
            if !candidate.manual {
                return Some(not_visible());
            }
            if str_body(body, "reason").is_none_or(|text| text.trim().is_empty()) {
                return Some(problem(
                    422,
                    "INVALID_REQUEST",
                    "Unprocessable",
                    "A rejection reason is required",
                ));
            }
            if !manual_payload_matches(&candidate, body) {
                return Some(stale_receipt());
            }
            Some(decision_response(
                &mut store, &candidate, "reject", body, headers,
            ))
        }
        ("POST", Some(handle), Some("abstentions")) => {
            let Some(candidate) = store.get(project, handle) else {
                return Some(not_visible());
            };
            let candidate = candidate.clone();
            let matches = if candidate.manual {
                int_body(body, "candidateRevision") == Some(candidate.candidate_revision)
                    && int_body(body, "expectedCandidateRevision") == Some(0)
                    && str_body(body, "sourceVersionId") == Some(candidate.source_version_id)
                    && int_body(body, "sourceVersionRevision") == Some(1)
                    && str_body(body, "constrainedContractVersion")
                        == Some("manual-entity-capture.v1")
                    && str_body(body, "evidenceDigest") == Some(candidate.anchor_digest)
                    && body
                        .get("previousDecisionDigest")
                        .is_none_or(Value::is_null)
            } else {
                int_body(body, "candidateRevision") == Some(candidate.candidate_revision)
                    && str_body(body, "sourceVersionId") == Some(candidate.source_version_id)
                    && int_body(body, "sourceVersionRevision")
                        == Some(candidate.source_version_revision)
                    && str_body(body, "constrainedContractVersion") == Some(candidate.constrained)
                    && (body.get("evidenceDigest").is_none()
                        || body.get("evidenceDigest").is_some_and(Value::is_null)
                        || str_body(body, "evidenceDigest") == Some(candidate.evidence_digest))
            };
            if !matches {
                return Some(stale_receipt());
            }
            Some(decision_response(
                &mut store, &candidate, "abstain", body, headers,
            ))
        }
        ("POST", Some(handle), Some("confirmations" | "rejections")) => {
            let _ = handle;
            Some((
                200,
                json!({
                    "requestId": "req-fake-review",
                    "candidateId": handle,
                    "decision": "confirmed",
                }),
            ))
        }
        _ => None,
    }
}
