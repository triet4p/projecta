//! Connector-command fixture tests against the fake runtime: catalog,
//! the full installation lifecycle (create, update, enable, disable),
//! sync-to-terminal with polling and idempotent replay, retry,
//! disabled/forbidden refusals, cross-project isolation, secret-field
//! refusal with no request sent, malformed input with no side effects,
//! and restart durability. The fake mirrors the server projections; the
//! client contract under test is argv, scoped headers, envelopes,
//! terminal states, and exit codes.
use super::{execute, ExecResult};
use crate::fake_runtime_tests::{
    document, ready_fixture, Fixture, HANDLE_A, HANDLE_B, HANDLE_C, RUNTIME_ID,
};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::time::{SystemTime, UNIX_EPOCH};

const ALPHA: &str = "ci-seed-alpha";
const BRAVO: &str = "ci-seed-bravo";
const ALPHA_SEED_RUN: &str = "cr-seed-alpha";

fn run_parts(fixture: &Fixture, parts: &[&str]) -> ExecResult {
    let tokens: Vec<OsString> = parts.iter().map(OsString::from).collect();
    execute(&tokens, &fixture.config)
}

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

fn run_raw_input(fixture: &Fixture, label: &str, parts: &[&str], raw: &str) -> ExecResult {
    let mut tokens: Vec<OsString> = parts.iter().map(OsString::from).collect();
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
    std::fs::write(&path, raw).expect("raw input file");
    tokens.push(OsString::from("--input"));
    tokens.push(path.into_os_string());
    tokens.push(OsString::from("--json"));
    execute(&tokens, &fixture.config)
}

fn result_of(run: &ExecResult) -> Value {
    let body = document(run);
    assert_eq!(body["ok"], true, "stdout: {}", run.stdout);
    body["result"].clone()
}

fn error_of(run: &ExecResult) -> Value {
    let body = document(run);
    assert_eq!(body["ok"], false, "stdout: {}", run.stdout);
    body["error"].clone()
}

fn records_containing(fixture: &Fixture, needle: &str) -> Vec<String> {
    fixture
        .api
        .records()
        .into_iter()
        .filter(|record| record.contains(needle))
        .collect()
}

fn create_inst(fixture: &Fixture, label: &str, fixture_reference: &str) -> Value {
    let run = run_json(
        fixture,
        label,
        &["connector", "create", "--project", HANDLE_A],
        Some(&json!({
            "connectorType": "json-mock",
            "fixtureReference": fixture_reference,
            "capabilities": ["inbound-import"],
        })),
    );
    assert_eq!(run.exit_code, 0, "stdout: {}", run.stdout);
    result_of(&run)
}

fn enable_inst(fixture: &Fixture, label: &str, handle: &str) {
    let run = run_json(
        fixture,
        label,
        &["connector", "enable", handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(run.exit_code, 0, "stdout: {}", run.stdout);
    assert_eq!(result_of(&run)["enabled"], true);
}

#[test]
fn catalog_and_installation_lifecycle() {
    let fixture = ready_fixture("connector-lifecycle", false, RUNTIME_ID, false);

    let catalog = run_json(&fixture, "catalog", &["connector", "catalog"], None);
    assert_eq!(catalog.exit_code, 0, "stdout: {}", catalog.stdout);
    let catalog_body = result_of(&catalog);
    let types: Vec<&str> = catalog_body["items"]
        .as_array()
        .expect("catalog items")
        .iter()
        .filter_map(|item| item["connectorType"].as_str())
        .collect();
    assert_eq!(
        types,
        ["json-mock", "teams", "github-public-issues"],
        "{}",
        catalog.stdout
    );

    let created = create_inst(&fixture, "create", "fixture://alpha-new");
    let handle = created["handle"]
        .as_str()
        .expect("created handle")
        .to_string();
    assert!(handle.starts_with("ci-created-"), "{handle}");
    assert_eq!(created["enabled"], false);
    assert_eq!(created["revision"], 1);
    assert_eq!(created["connectorType"], "json-mock");
    assert_eq!(created["fixtureConfigured"], true);
    assert_eq!(created["secretConfigured"], false);
    assert_eq!(created["scope"]["projectHandle"], HANDLE_A);
    assert!(!catalog_is_leaky(&created), "{created}");

    let listed = run_json(
        &fixture,
        "list",
        &["connector", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    let listed_body = result_of(&listed);
    let handles: Vec<&str> = listed_body["items"]
        .as_array()
        .expect("installations")
        .iter()
        .filter_map(|item| item["handle"].as_str())
        .collect();
    assert!(handles.contains(&ALPHA) && handles.contains(&handle.as_str()));

    let empty = run_json(
        &fixture,
        "list-empty",
        &["connector", "list", "--project", HANDLE_C],
        None,
    );
    assert_eq!(empty.exit_code, 0, "stdout: {}", empty.stdout);
    assert_eq!(
        result_of(&empty)["items"].as_array().expect("items").len(),
        0
    );

    let updated = run_json(
        &fixture,
        "update",
        &["connector", "update", &handle, "--project", HANDLE_A],
        Some(&json!({
            "expectedRevision": 1,
            "fixtureReference": "fixture://alpha-updated",
            "capabilities": ["inbound-import"],
        })),
    );
    assert_eq!(updated.exit_code, 0, "stdout: {}", updated.stdout);
    assert_eq!(result_of(&updated)["revision"], 2);

    // Enable with no supplied revision resolves the current one first.
    let enabled = run_json(
        &fixture,
        "enable",
        &["connector", "enable", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(enabled.exit_code, 0, "stdout: {}", enabled.stdout);
    assert_eq!(result_of(&enabled)["enabled"], true);
    assert_eq!(result_of(&enabled)["revision"], 3);

    let disabled = run_json(
        &fixture,
        "disable",
        &[
            "connector",
            "disable",
            &handle,
            "--project",
            HANDLE_A,
            "--expected-revision",
            "3",
        ],
        None,
    );
    assert_eq!(disabled.exit_code, 0, "stdout: {}", disabled.stdout);
    assert_eq!(result_of(&disabled)["enabled"], false);
    assert_eq!(result_of(&disabled)["revision"], 4);

    // A stale toggle revision writes nothing.
    let stale = run_json(
        &fixture,
        "disable-stale",
        &[
            "connector",
            "disable",
            &handle,
            "--project",
            HANDLE_A,
            "--expected-revision",
            "1",
        ],
        None,
    );
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    assert_eq!(error_of(&stale)["code"], "CONNECTOR_CONFLICT");
    let shown = run_json(
        &fixture,
        "show-after-stale",
        &["connector", "show", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(result_of(&shown)["revision"], 4);

    let enabled_again = run_json(
        &fixture,
        "enable-again",
        &["connector", "enable", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(result_of(&enabled_again)["enabled"], true);

    // Deletion is explicitly unsupported by the API: refusal, no write.
    let delete = run_json(
        &fixture,
        "delete",
        &["connector", "delete", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(delete.exit_code, 7, "stdout: {}", delete.stdout);
    assert_eq!(error_of(&delete)["code"], "CONNECTOR_DELETE_UNSUPPORTED");
    let still_there = run_json(
        &fixture,
        "show-after-delete",
        &["connector", "show", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(still_there.exit_code, 0, "stdout: {}", still_there.stdout);

    let text = run_parts(
        &fixture,
        &["connector", "show", &handle, "--project", HANDLE_A],
    );
    assert_eq!(text.exit_code, 0, "stdout: {}", text.stdout);
    assert!(text.stdout.contains(&handle), "{}", text.stdout);
    assert!(text.stdout.contains("Enabled: true"), "{}", text.stdout);
    assert!(text.stderr.is_empty(), "{}", text.stderr);
}

fn catalog_is_leaky(created: &Value) -> bool {
    created.to_string().contains("fixtureReference") || created.to_string().contains("fixture://")
}

#[test]
fn sync_runs_to_terminal_with_polling_replay_and_retry() {
    let fixture = ready_fixture("connector-sync", false, RUNTIME_ID, false);

    // Disabled installation: explicit refusal before any run POST.
    let bravo_runs = format!("POST /v1/projects/{HANDLE_B}/connectors/installations/{BRAVO}/runs");
    let before = records_containing(&fixture, &bravo_runs).len();
    let disabled = run_json(
        &fixture,
        "sync-disabled",
        &["connector", "sync", BRAVO, "--project", HANDLE_B],
        None,
    );
    assert_eq!(disabled.exit_code, 6, "stdout: {}", disabled.stdout);
    assert_eq!(error_of(&disabled)["code"], "CONNECTOR_DISABLED");
    assert_eq!(records_containing(&fixture, &bravo_runs).len(), before);

    // Alpha sync reaches a terminal succeeded state; replaying the same
    // idempotency key returns the same run as replayed, no second run.
    let sync_parts = [
        "connector",
        "sync",
        ALPHA,
        "--project",
        HANDLE_A,
        "--idempotency-key",
        "sync-key-alpha-0001",
    ];
    let synced = run_json(&fixture, "sync-alpha", &sync_parts, None);
    assert_eq!(synced.exit_code, 0, "stdout: {}", synced.stdout);
    let run_body = result_of(&synced);
    assert_eq!(run_body["state"], "succeeded");
    let run_handle = run_body["handle"].as_str().expect("run handle").to_string();
    assert_ne!(run_handle, ALPHA_SEED_RUN);

    let replayed = run_json(&fixture, "sync-alpha-replay", &sync_parts, None);
    assert_eq!(replayed.exit_code, 0, "stdout: {}", replayed.stdout);
    assert_eq!(result_of(&replayed)["state"], "replayed");
    assert_eq!(result_of(&replayed)["handle"], run_handle);

    let runs = run_json(
        &fixture,
        "run-list",
        &["connector", "run", "list", ALPHA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(runs.exit_code, 0, "stdout: {}", runs.stdout);
    assert_eq!(result_of(&runs)["items"].as_array().expect("runs").len(), 2);

    for verb in ["show", "status", "read"] {
        let read = run_json(
            &fixture,
            "run-read",
            &[
                "connector",
                "run",
                verb,
                ALPHA,
                &run_handle,
                "--project",
                HANDLE_A,
            ],
            None,
        );
        assert_eq!(read.exit_code, 0, "{verb}: {}", read.stdout);
        assert_eq!(result_of(&read)["state"], "succeeded");
    }

    // The server retries only failed runs: retrying this succeeded run
    // is an explicit lifecycle conflict and creates nothing. (A failed
    // parent's successful retry is covered below.)
    let refused_retry = run_json(
        &fixture,
        "run-retry-succeeded",
        &[
            "connector",
            "run",
            "retry",
            ALPHA,
            &run_handle,
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(
        refused_retry.exit_code, 6,
        "stdout: {}",
        refused_retry.stdout
    );
    assert_eq!(error_of(&refused_retry)["code"], "CONNECTOR_CONFLICT");
    let runs_after_refusal = run_json(
        &fixture,
        "run-list-after-refusal",
        &["connector", "run", "list", ALPHA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(
        result_of(&runs_after_refusal)["items"]
            .as_array()
            .expect("runs")
            .len(),
        2
    );

    // Slow fixture: the accepted running state is polled, never
    // reported as complete, until the terminal succeeded read.
    let slow = create_inst(&fixture, "create-slow", "fixture://slow");
    let slow_handle = slow["handle"].as_str().expect("slow handle").to_string();
    enable_inst(&fixture, "enable-slow", &slow_handle);
    let slow_synced = run_json(
        &fixture,
        "sync-slow",
        &["connector", "sync", &slow_handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(slow_synced.exit_code, 0, "stdout: {}", slow_synced.stdout);
    assert_eq!(result_of(&slow_synced)["state"], "succeeded");
    let slow_run = result_of(&slow_synced)["handle"]
        .as_str()
        .expect("slow run")
        .to_string();
    let polls = records_containing(
        &fixture,
        &format!(
            "GET /v1/projects/{HANDLE_A}/connectors/installations/{slow_handle}/runs/{slow_run}"
        ),
    );
    assert!(polls.len() >= 2, "expected terminal polling, got {polls:?}");

    // Failed fixture: sync refuses with the safe failure code named,
    // while reading the failed run back stays a successful read.
    let failed = create_inst(&fixture, "create-failed", "fixture://failed");
    let failed_handle = failed["handle"]
        .as_str()
        .expect("failed handle")
        .to_string();
    enable_inst(&fixture, "enable-failed", &failed_handle);
    let failed_sync = run_json(
        &fixture,
        "sync-failed",
        &["connector", "sync", &failed_handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(failed_sync.exit_code, 7, "stdout: {}", failed_sync.stdout);
    let failure = error_of(&failed_sync);
    assert_eq!(failure["code"], "CONNECTOR_RUN_FAILED");
    assert!(failure["message"]
        .as_str()
        .expect("message")
        .contains("ADAPTER_FAILED"));

    let failed_runs = run_json(
        &fixture,
        "run-list-failed",
        &[
            "connector",
            "run",
            "list",
            &failed_handle,
            "--project",
            HANDLE_A,
        ],
        None,
    );
    let failed_items = result_of(&failed_runs)["items"]
        .as_array()
        .expect("failed runs")
        .clone();
    let failed_run = failed_items
        .iter()
        .find(|item| item["state"] == "failed")
        .expect("failed run listed")["handle"]
        .as_str()
        .expect("failed run handle")
        .to_string();
    let failed_read = run_json(
        &fixture,
        "run-show-failed",
        &[
            "connector",
            "run",
            "show",
            &failed_handle,
            &failed_run,
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(failed_read.exit_code, 0, "stdout: {}", failed_read.stdout);
    assert_eq!(result_of(&failed_read)["failureCode"], "ADAPTER_FAILED");

    // Explicit revisions: installation revision 2, run revision 1.
    let recovered = run_json(
        &fixture,
        "run-retry-failed-explicit",
        &[
            "connector",
            "run",
            "retry",
            &failed_handle,
            &failed_run,
            "--project",
            HANDLE_A,
            "--expected-revision",
            "2",
            "--run-revision",
            "1",
        ],
        None,
    );
    let stale_retry = run_json(
        &fixture,
        "run-retry-stale",
        &[
            "connector",
            "run",
            "retry",
            &failed_handle,
            &failed_run,
            "--project",
            HANDLE_A,
            "--expected-revision",
            "2",
            "--run-revision",
            "99",
        ],
        None,
    );
    assert_eq!(stale_retry.exit_code, 6, "stdout: {}", stale_retry.stdout);
    assert_eq!(error_of(&stale_retry)["code"], "CONNECTOR_CONFLICT");
    assert_eq!(recovered.exit_code, 0, "stdout: {}", recovered.stdout);
    assert_eq!(result_of(&recovered)["state"], "replayed");
    assert_ne!(result_of(&recovered)["handle"], failed_run);
}

#[test]
fn sync_poll_budget_exhaustion_refuses_as_not_terminal() {
    let fixture = ready_fixture("connector-poll-exhaustion", false, RUNTIME_ID, false);
    let never = create_inst(&fixture, "create-never", "fixture://never");
    let handle = never["handle"].as_str().expect("never handle").to_string();
    enable_inst(&fixture, "enable-never", &handle);
    let run = run_json(
        &fixture,
        "sync-never",
        &["connector", "sync", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(run.exit_code, 8, "stdout: {}", run.stdout);
    assert_eq!(error_of(&run)["code"], "CONNECTOR_RUN_NOT_TERMINAL");
    let listed = run_json(
        &fixture,
        "run-list-never",
        &["connector", "run", "list", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    let items = result_of(&listed)["items"]
        .as_array()
        .expect("runs")
        .clone();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["state"], "running");
}

#[test]
fn refusals_secret_fields_and_malformed_input_write_nothing() {
    let fixture = ready_fixture("connector-refusals", false, RUNTIME_ID, false);

    let forbidden = run_json(
        &fixture,
        "create-forbidden",
        &["connector", "create", "--project", HANDLE_A],
        Some(&json!({
            "connectorType": "json-mock",
            "fixtureReference": "fixture://forbidden-probe",
        })),
    );
    assert_eq!(forbidden.exit_code, 5, "stdout: {}", forbidden.stdout);
    assert_eq!(error_of(&forbidden)["code"], "CONNECTOR_FORBIDDEN");

    // Alpha's handle is not visible under project B.
    let cross = run_json(
        &fixture,
        "cross-project",
        &["connector", "show", ALPHA, "--project", HANDLE_B],
        None,
    );
    assert_eq!(cross.exit_code, 7, "stdout: {}", cross.stdout);
    assert_eq!(error_of(&cross)["code"], "CONNECTOR_NOT_FOUND");

    let missing = run_json(
        &fixture,
        "show-missing",
        &[
            "connector",
            "show",
            "ci-missing-9999",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(missing.exit_code, 7, "stdout: {}", missing.stdout);
    assert_eq!(error_of(&missing)["code"], "CONNECTOR_NOT_FOUND");

    // Secret-like input fields refuse before any request, and the
    // secret values never appear in either output stream.
    let posts_before = records_containing(&fixture, "POST").len();
    let secret_run = run_json(
        &fixture,
        "create-secret",
        &["connector", "create", "--project", HANDLE_A],
        Some(&json!({
            "connectorType": "json-mock",
            "fixtureReference": "fixture://alpha",
            "token": "super-secret-value-123",
        })),
    );
    assert_eq!(secret_run.exit_code, 2, "stdout: {}", secret_run.stdout);
    assert_eq!(error_of(&secret_run)["code"], "INPUT_INVALID");
    assert!(!secret_run.stdout.contains("super-secret-value-123"));
    assert!(!secret_run.stderr.contains("super-secret-value-123"));

    let nested_secret = run_json(
        &fixture,
        "create-nested-secret",
        &["connector", "create", "--project", HANDLE_A],
        Some(&json!({
            "connectorType": "json-mock",
            "fixtureReference": "fixture://alpha",
            "credentials": {"apiKey": "sk-live-should-never-appear"},
        })),
    );
    assert_eq!(
        nested_secret.exit_code, 2,
        "stdout: {}",
        nested_secret.stdout
    );
    assert!(!nested_secret.stdout.contains("sk-live-should-never-appear"));
    assert_eq!(records_containing(&fixture, "POST").len(), posts_before);

    // Malformed JSON and unknown fields also write nothing.
    let malformed = run_raw_input(
        &fixture,
        "create-malformed",
        &["connector", "create", "--project", HANDLE_A],
        "{not json",
    );
    assert_eq!(malformed.exit_code, 2, "stdout: {}", malformed.stdout);
    assert_eq!(error_of(&malformed)["code"], "INPUT_INVALID");

    let unknown = run_json(
        &fixture,
        "create-unknown-field",
        &["connector", "create", "--project", HANDLE_A],
        Some(&json!({
            "connectorType": "json-mock",
            "fixtureReference": "fixture://alpha",
            "surprise": 1,
        })),
    );
    assert_eq!(unknown.exit_code, 2, "stdout: {}", unknown.stdout);
    assert_eq!(records_containing(&fixture, "POST").len(), posts_before);

    // A setup handle is a reference, not a secret to echo: it reaches
    // the API but never the CLI output.
    let teams = run_parts(
        &fixture,
        &[
            "connector",
            "create",
            "--project",
            HANDLE_A,
            "--connector-type",
            "teams",
            "--teams-setup-handle",
            "teamsetuphandle123",
            "--json",
        ],
    );
    assert_eq!(teams.exit_code, 0, "stdout: {}", teams.stdout);
    let teams_body = result_of(&teams);
    assert_eq!(teams_body["secretConfigured"], true);
    assert!(!teams.stdout.contains("teamsetuphandle123"));
    assert!(!teams.stderr.contains("teamsetuphandle123"));

    // Updating a Teams setup handle rebases secret config without echo.
    let teams_handle = teams_body["handle"]
        .as_str()
        .expect("teams handle")
        .to_string();
    let updated_teams = run_parts(
        &fixture,
        &[
            "connector",
            "update",
            &teams_handle,
            "--project",
            HANDLE_A,
            "--teams-setup-handle",
            "teamsetuphandle999",
            "--expected-revision",
            "1",
            "--json",
        ],
    );
    assert_eq!(
        updated_teams.exit_code, 0,
        "stdout: {}",
        updated_teams.stdout
    );
    let updated_body = result_of(&updated_teams);
    assert_eq!(updated_body["revision"], 2);
    assert_eq!(updated_body["secretConfigured"], true);
    assert!(!updated_teams.stdout.contains("teamsetuphandle999"));

    // GitHub Public Issues creation binds its operator setup handle.
    let github = run_parts(
        &fixture,
        &[
            "connector",
            "create",
            "--project",
            HANDLE_A,
            "--connector-type",
            "github-public-issues",
            "--github-setup-handle",
            "githubhandle1234",
            "--json",
        ],
    );
    assert_eq!(github.exit_code, 0, "stdout: {}", github.stdout);
    let github_body = result_of(&github);
    assert_eq!(github_body["connectorType"], "github-public-issues");
    assert_eq!(github_body["secretConfigured"], false);
    assert_eq!(github_body["setupStatus"], "ready");
    assert!(!github.stdout.contains("githubhandle1234"));
    assert!(!github.stderr.contains("githubhandle1234"));

    let flagged = run_parts(
        &fixture,
        &[
            "connector",
            "create",
            "--project",
            HANDLE_A,
            "--fixture-reference",
            "fixture://flag-made",
            "--json",
        ],
    );
    assert_eq!(flagged.exit_code, 0, "stdout: {}", flagged.stdout);
    assert_eq!(result_of(&flagged)["connectorType"], "json-mock");
}

#[test]
fn installation_and_runs_survive_restart() {
    let mut fixture = ready_fixture("connector-restart", false, RUNTIME_ID, false);
    let created = create_inst(&fixture, "restart-create", "fixture://durable");
    let handle = created["handle"].as_str().expect("handle").to_string();
    enable_inst(&fixture, "restart-enable", &handle);
    let synced = run_json(
        &fixture,
        "restart-sync",
        &["connector", "sync", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(synced.exit_code, 0, "stdout: {}", synced.stdout);
    let run_handle = result_of(&synced)["handle"]
        .as_str()
        .expect("run handle")
        .to_string();
    let revision = result_of(&synced)["revision"].clone();

    fixture.api.restart();
    fixture.config.api_port = fixture.api.port();

    let shown = run_json(
        &fixture,
        "restart-show",
        &["connector", "show", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(shown.exit_code, 0, "stdout: {}", shown.stdout);
    assert_eq!(result_of(&shown)["enabled"], true);
    let listed = run_json(
        &fixture,
        "restart-list",
        &["connector", "run", "list", &handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    assert_eq!(
        result_of(&listed)["items"].as_array().expect("runs").len(),
        1
    );
    let read = run_json(
        &fixture,
        "restart-run-show",
        &[
            "connector",
            "run",
            "show",
            &handle,
            &run_handle,
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(read.exit_code, 0, "stdout: {}", read.stdout);
    assert_eq!(result_of(&read)["state"], "succeeded");
    assert_eq!(result_of(&read)["revision"], revision);
}
