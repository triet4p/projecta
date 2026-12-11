//! Review-command fixture tests against the fake runtime: source-first
//! list/show/validate, receipt-backed approve/reject/abstain with
//! idempotent replay and restart readback, and the stale,
//! failed-validation, ineligible, malformed, and cross-project
//! refusals. The fake enforces scoped-intent and receipt semantics
//! mirroring the server; the client contract under test is argv,
//! headers, bodies, envelopes, and exit codes.
use super::{execute, ExecResult};
use crate::fake_runtime_tests::{document, ready_fixture, Fixture, HANDLE_A, HANDLE_B, RUNTIME_ID};
use crate::review_fake_api::{
    MANUAL_BAD, MANUAL_OK, MANUAL_REJECT, MANUAL_STALE, PLAIN_BAD, PLAIN_OK,
};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::time::{SystemTime, UNIX_EPOCH};

fn run_json(fixture: &Fixture, label: &str, parts: &[&str], input: Option<&Value>) -> ExecResult {
    let mut tokens: Vec<OsString> = parts.iter().map(OsString::from).collect();
    if let Some(body) = input {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let root = fixture
            .config
            .roots
            .data_root
            .clone()
            .expect("fixture data root");
        let path = root.join(format!("{label}-{unique}.json"));
        std::fs::write(&path, body.to_string()).expect("input file");
        tokens.push(OsString::from("--input"));
        tokens.push(path.into_os_string());
    }
    tokens.push(OsString::from("--json"));
    execute(&tokens, &fixture.config)
}

fn records_containing(fixture: &Fixture, needle: &str) -> Vec<String> {
    fixture
        .api
        .records()
        .into_iter()
        .filter(|record| record.contains(needle))
        .collect()
}

#[test]
fn review_lifecycle_receipt_replay_restart_and_isolation() {
    let mut fixture = ready_fixture("review-life", false, RUNTIME_ID, false);

    let list_a = run_json(
        &fixture,
        "list-a",
        &["review", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(list_a.exit_code, 0, "stdout: {}", list_a.stdout);
    let list_body = document(&list_a);
    let handles: Vec<&str> = list_body["result"]["candidates"]
        .as_array()
        .expect("candidates")
        .iter()
        .filter_map(|item| item.get("handle").and_then(Value::as_str))
        .collect();
    assert!(handles.contains(&MANUAL_OK), "handles: {handles:?}");
    assert!(!handles.contains(&"candidate-h-manual-b-0007"));

    let list_b = run_json(
        &fixture,
        "list-b",
        &["review", "list", "--project", HANDLE_B],
        None,
    );
    assert_eq!(list_b.exit_code, 0, "stdout: {}", list_b.stdout);
    let list_b_body = document(&list_b);
    let handles_b = list_b_body["result"]["candidates"]
        .as_array()
        .expect("candidates")
        .iter()
        .filter_map(|item| item.get("handle").and_then(Value::as_str))
        .collect::<Vec<_>>();
    assert!(!handles_b.contains(&MANUAL_OK));

    // Source-first read: payload, source version, and validation state
    // are all present before any decision surface is used.
    let show = run_json(
        &fixture,
        "show",
        &["review", "show", MANUAL_OK, "--project", HANDLE_A],
        None,
    );
    assert_eq!(show.exit_code, 0, "stdout: {}", show.stdout);
    let detail = document(&show)["result"].clone();
    assert_eq!(detail["validationState"], "extracted");
    assert_eq!(detail["candidateRevision"], 1);
    assert!(detail["sourceVersion"]["sourceVersionId"]
        .as_str()
        .is_some_and(|text| text.starts_with("sv_")));
    assert!(detail["manualCapture"].is_object());
    assert_eq!(detail["reviewReceipt"]["state"], "not-recorded");

    let validated = run_json(
        &fixture,
        "validate",
        &["review", "validate", MANUAL_OK, "--project", HANDLE_A],
        None,
    );
    assert_eq!(validated.exit_code, 0, "stdout: {}", validated.stdout);
    assert_eq!(document(&validated)["result"]["conforms"], true);

    let approve_parts = [
        "review",
        "approve",
        MANUAL_OK,
        "--project",
        HANDLE_A,
        "--idempotency-key",
        "review-approve-1",
    ];
    let approved = run_json(&fixture, "approve", &approve_parts, None);
    assert_eq!(approved.exit_code, 0, "stdout: {}", approved.stdout);
    let approval = document(&approved)["result"].clone();
    assert_eq!(approval["outcome"], "accepted");
    assert_eq!(approval["materializationState"], "blocked");
    assert_eq!(approval["reasonCode"], "MATERIALIZATION_NOT_AUTHORIZED");
    let receipt_id = approval["receipt"]["receiptId"]
        .as_str()
        .expect("receipt id")
        .to_string();
    let receipt_digest = approval["receipt"]["receiptDigest"]
        .as_str()
        .expect("receipt digest")
        .to_string();
    assert!(receipt_id.starts_with("rr1_"));

    // Idempotent replay: the same key returns the same receipt.
    let replayed = run_json(&fixture, "approve-replay", &approve_parts, None);
    assert_eq!(replayed.exit_code, 0, "stdout: {}", replayed.stdout);
    let replay_body = document(&replayed)["result"].clone();
    assert_eq!(replay_body["outcome"], "replayed");
    assert_eq!(
        replay_body["receipt"]["receiptId"].as_str(),
        Some(receipt_id.as_str())
    );
    assert_eq!(
        replay_body["receipt"]["receiptDigest"].as_str(),
        Some(receipt_digest.as_str())
    );

    // A different key after a recorded receipt conflicts (exit 6) and
    // writes no second receipt.
    let conflict = run_json(
        &fixture,
        "approve-conflict",
        &[
            "review",
            "approve",
            MANUAL_OK,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-approve-2",
        ],
        None,
    );
    assert_eq!(conflict.exit_code, 6, "stdout: {}", conflict.stdout);
    assert_eq!(
        document(&conflict)["error"]["code"],
        "REVIEW_RECEIPT_CONFLICT"
    );

    // Receipt readback through the source-first detail.
    let after = run_json(
        &fixture,
        "show-after",
        &["review", "show", MANUAL_OK, "--project", HANDLE_A],
        None,
    );
    assert_eq!(after.exit_code, 0, "stdout: {}", after.stdout);
    let after_body = document(&after)["result"].clone();
    assert_eq!(after_body["reviewReceipt"]["state"], "accepted");
    assert_eq!(
        after_body["reviewReceipt"]["receiptDigest"].as_str(),
        Some(receipt_digest.as_str())
    );

    // The CLI never invoked a materializing or core-decision endpoint.
    assert!(records_containing(&fixture, "/confirmations").is_empty());
    assert!(records_containing(&fixture, "/rejections").is_empty());

    // Restart durability: a fresh listener over the same store still
    // shows the same receipt, and replaying the same key after the
    // restart returns that same receipt again.
    fixture.api.restart();
    fixture.config.api_port = fixture.api.port();
    let restarted_show = run_json(
        &fixture,
        "show-restarted",
        &["review", "show", MANUAL_OK, "--project", HANDLE_A],
        None,
    );
    assert_eq!(
        restarted_show.exit_code, 0,
        "stdout: {}",
        restarted_show.stdout
    );
    let restarted_body = document(&restarted_show)["result"].clone();
    assert_eq!(
        restarted_body["reviewReceipt"]["receiptDigest"].as_str(),
        Some(receipt_digest.as_str())
    );
    let restarted_replay = run_json(&fixture, "approve-restarted", &approve_parts, None);
    assert_eq!(
        restarted_replay.exit_code, 0,
        "stdout: {}",
        restarted_replay.stdout
    );
    assert_eq!(
        document(&restarted_replay)["result"]["receipt"]["receiptDigest"].as_str(),
        Some(receipt_digest.as_str())
    );

    // Cross-project: the same candidate in project B is not visible,
    // and no decision is posted there.
    let cross = run_json(
        &fixture,
        "approve-cross",
        &[
            "review",
            "approve",
            MANUAL_OK,
            "--project",
            HANDLE_B,
            "--idempotency-key",
            "review-cross-1",
        ],
        None,
    );
    assert_eq!(cross.exit_code, 7, "stdout: {}", cross.stdout);
    let cross_records: Vec<String> = records_containing(&fixture, "manual-approvals")
        .into_iter()
        .filter(|record| record.contains(HANDLE_B))
        .collect();
    assert!(cross_records.is_empty(), "records: {cross_records:?}");
}

#[test]
fn review_reject_abstain_and_ineligible_guards() {
    let fixture = ready_fixture("review-decisions", false, RUNTIME_ID, false);

    // Manual rejection is receipt-backed and replays idempotently; it
    // does not require a prior validation (as in the desktop screen).
    let reject_parts = [
        "review",
        "reject",
        MANUAL_REJECT,
        "--project",
        HANDLE_A,
        "--reason",
        "Không phù hợp với nguồn",
        "--idempotency-key",
        "review-reject-1",
    ];
    let rejected = run_json(&fixture, "reject", &reject_parts, None);
    assert_eq!(rejected.exit_code, 0, "stdout: {}", rejected.stdout);
    let rejection = document(&rejected)["result"].clone();
    assert_eq!(rejection["decision"], "rejected");
    assert_eq!(rejection["receipt"]["decision"], "reject");
    let rejection_digest = rejection["receipt"]["receiptDigest"]
        .as_str()
        .expect("digest")
        .to_string();
    let rejected_replay = run_json(&fixture, "reject-replay", &reject_parts, None);
    assert_eq!(
        rejected_replay.exit_code, 0,
        "stdout: {}",
        rejected_replay.stdout
    );
    assert_eq!(
        document(&rejected_replay)["result"]["receipt"]["receiptDigest"].as_str(),
        Some(rejection_digest.as_str())
    );
    assert_eq!(document(&rejected_replay)["result"]["outcome"], "replayed");

    // Manual abstention is receipt-backed for a candidate whose
    // validation does not conform (desktop parity: no validation gate).
    let abstained = run_json(
        &fixture,
        "abstain-bad",
        &[
            "review",
            "abstain",
            MANUAL_BAD,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-abstain-bad-1",
        ],
        None,
    );
    assert_eq!(abstained.exit_code, 0, "stdout: {}", abstained.stdout);
    assert_eq!(
        document(&abstained)["result"]["receipt"]["decision"],
        "abstain"
    );

    // Fresh failed-validation manual candidate: validation is run,
    // does not conform, and approval stops before any receipt.
    let fixture2 = ready_fixture("review-bad-approve", false, RUNTIME_ID, false);
    let failed = run_json(
        &fixture2,
        "approve-failed-validation",
        &[
            "review",
            "approve",
            MANUAL_BAD,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-approve-failed-1",
        ],
        None,
    );
    assert_eq!(failed.exit_code, 7, "stdout: {}", failed.stdout);
    assert_eq!(document(&failed)["error"]["code"], "VALIDATION_FAILED");
    assert!(records_containing(&fixture2, MANUAL_BAD)
        .iter()
        .all(|record| { !record.contains("manual-approvals") }));
    let bad_show = run_json(
        &fixture2,
        "show-bad",
        &["review", "show", MANUAL_BAD, "--project", HANDLE_A],
        None,
    );
    assert_eq!(
        document(&bad_show)["result"]["reviewReceipt"]["state"],
        "not-recorded"
    );

    // Stale source: refused before validation or any decision post.
    let stale = run_json(
        &fixture,
        "approve-stale",
        &[
            "review",
            "approve",
            MANUAL_STALE,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-approve-stale-1",
        ],
        None,
    );
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    assert_eq!(document(&stale)["error"]["code"], "REVIEW_RECEIPT_STALE");
    let stale_posts: Vec<String> = fixture
        .api
        .records()
        .into_iter()
        .filter(|record| {
            record.contains(MANUAL_STALE)
                && (record.contains("validations") || record.contains("manual-approvals"))
        })
        .collect();
    assert!(stale_posts.is_empty(), "records: {stale_posts:?}");

    // Non-manual candidates have no receipt-backed approval or
    // rejection, and no core decision endpoint is touched.
    let plain_approve = run_json(
        &fixture,
        "approve-plain",
        &[
            "review",
            "approve",
            PLAIN_OK,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-approve-plain-1",
        ],
        None,
    );
    assert_eq!(
        plain_approve.exit_code, 7,
        "stdout: {}",
        plain_approve.stdout
    );
    assert_eq!(
        document(&plain_approve)["error"]["code"],
        "REVIEW_APPROVAL_INELIGIBLE"
    );
    let plain_reject = run_json(
        &fixture,
        "reject-plain",
        &[
            "review",
            "reject",
            PLAIN_OK,
            "--project",
            HANDLE_A,
            "--reason",
            "Không dùng",
            "--idempotency-key",
            "review-reject-plain-1",
        ],
        None,
    );
    assert_eq!(plain_reject.exit_code, 7, "stdout: {}", plain_reject.stdout);
    assert_eq!(
        document(&plain_reject)["error"]["code"],
        "REVIEW_REJECTION_INELIGIBLE"
    );
    assert!(records_containing(&fixture, "/confirmations").is_empty());
    assert!(records_containing(&fixture, "/rejections").is_empty());

    // Non-manual abstention requires conforming validation, exactly
    // the gate the desktop screen applies to its decision buttons.
    let plain_abstain = run_json(
        &fixture,
        "abstain-plain",
        &[
            "review",
            "abstain",
            PLAIN_OK,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-abstain-plain-1",
        ],
        None,
    );
    assert_eq!(
        plain_abstain.exit_code, 0,
        "stdout: {}",
        plain_abstain.stdout
    );
    assert_eq!(
        document(&plain_abstain)["result"]["receipt"]["decision"],
        "abstain"
    );

    let plain_bad_abstain = run_json(
        &fixture,
        "abstain-plain-bad",
        &[
            "review",
            "abstain",
            PLAIN_BAD,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-abstain-plain-bad-1",
        ],
        None,
    );
    assert_eq!(
        plain_bad_abstain.exit_code, 7,
        "stdout: {}",
        plain_bad_abstain.stdout
    );
    assert_eq!(
        document(&plain_bad_abstain)["error"]["code"],
        "VALIDATION_FAILED"
    );
}

#[test]
fn review_malformed_and_stale_input_never_write() {
    let fixture = ready_fixture("review-malformed", false, RUNTIME_ID, false);

    // Missing rejection reason: a usage error made before any request.
    let before = fixture.api.records().len();
    let no_reason = run_json(
        &fixture,
        "reject-no-reason",
        &[
            "review",
            "reject",
            MANUAL_OK,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-no-reason-1",
        ],
        None,
    );
    assert_eq!(no_reason.exit_code, 2, "stdout: {}", no_reason.stdout);
    assert_eq!(fixture.api.records().len(), before);

    // A reason supplied through --input works the same way.
    let with_reason = run_json(
        &fixture,
        "reject-input-reason",
        &[
            "review",
            "reject",
            MANUAL_REJECT,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-reject-input-1",
        ],
        Some(&json!({"reason": "Lý do từ input"})),
    );
    assert_eq!(with_reason.exit_code, 0, "stdout: {}", with_reason.stdout);
    assert_eq!(document(&with_reason)["result"]["decision"], "rejected");

    // A supplied candidate revision that no longer matches the fresh
    // detail is stale (exit 6) and posts no decision.
    let stale_input = run_json(
        &fixture,
        "approve-stale-input",
        &[
            "review",
            "approve",
            MANUAL_OK,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "review-stale-input-1",
        ],
        Some(&json!({"candidateRevision": 99})),
    );
    assert_eq!(stale_input.exit_code, 6, "stdout: {}", stale_input.stdout);
    assert_eq!(
        document(&stale_input)["error"]["code"],
        "REVIEW_RECEIPT_STALE"
    );
    assert!(records_containing(&fixture, "manual-approvals").is_empty());

    // Malformed JSON syntax is refused at input validation, before
    // any request reaches the fake API.
    let before = fixture.api.records().len();
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let root = fixture
        .config
        .roots
        .data_root
        .clone()
        .expect("fixture data root");
    let path = root.join(format!("broken-{unique}.json"));
    std::fs::write(&path, "{not json").expect("broken input");
    let malformed = execute(
        &[
            OsString::from("review"),
            OsString::from("approve"),
            OsString::from(MANUAL_OK),
            OsString::from("--project"),
            OsString::from(HANDLE_A),
            OsString::from("--input"),
            path.into_os_string(),
            OsString::from("--json"),
        ],
        &fixture.config,
    );
    assert_eq!(malformed.exit_code, 2, "stdout: {}", malformed.stdout);
    assert_eq!(fixture.api.records().len(), before);

    // Review validate surfaces non-conformance as a result, mirroring
    // the desktop validation panel, without recording a receipt.
    let bad_validation = run_json(
        &fixture,
        "validate-bad",
        &["review", "validate", MANUAL_BAD, "--project", HANDLE_A],
        None,
    );
    assert_eq!(
        bad_validation.exit_code, 0,
        "stdout: {}",
        bad_validation.stdout
    );
    assert_eq!(document(&bad_validation)["result"]["conforms"], false);
}
