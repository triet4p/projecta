//! Portable-transfer fixture tests against the fake runtime: verified
//! export to a file (hash/size, no-overwrite, integrity refusal), the
//! preview/apply/status/cancel lifecycle with confirm gating and
//! duplicate-import idempotence, corrupt and foreign-token refusals, and
//! restart readback. The fake mirrors the server's transfer contracts;
//! the client contract under test is argv, envelopes, streamed files,
//! digests, and exit codes.
use super::{execute, ExecResult};
use crate::fake_runtime_tests::{
    document, ready_fixture, Fixture, HANDLE_A, HANDLE_B, HANDLE_C, RUNTIME_ID,
};
use serde_json::Value;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_path(fixture: &Fixture, label: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    fixture
        .config
        .roots
        .data_root
        .clone()
        .expect("fixture data root")
        .join(format!("{label}-{unique}.projecta"))
}

fn run(fixture: &Fixture, parts: &[String]) -> ExecResult {
    let tokens: Vec<OsString> = parts.iter().map(OsString::from).collect();
    execute(&tokens, &fixture.config)
}

fn parts(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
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

fn export_archive(fixture: &Fixture, label: &str) -> PathBuf {
    let output = unique_path(fixture, label);
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        HANDLE_A,
        "--confirm",
        "--output",
    ]);
    tokens.push(output.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let run = run(fixture, &tokens);
    assert_eq!(run.exit_code, 0, "stdout: {}", run.stdout);
    output
}

#[test]
fn export_writes_a_verified_archive_and_refuses_reuse() {
    let fixture = ready_fixture("transfer-export", false, RUNTIME_ID, false);
    let output = unique_path(&fixture, "alpha-export");
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        HANDLE_A,
        "--confirm",
        "--output",
    ]);
    tokens.push(output.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let exported = run(&fixture, &tokens);
    assert_eq!(exported.exit_code, 0, "stdout: {}", exported.stdout);
    assert!(exported.stderr.is_empty());
    let result = result_of(&exported);
    let bytes = std::fs::read(&output).expect("export file kept");
    assert!(bytes.starts_with(b"PK"));
    assert_eq!(result["sha256"], crate::sha256::hex_digest(&bytes));
    assert_eq!(result["sizeBytes"], bytes.len());
    assert_eq!(result["verified"], true);
    assert_eq!(result["projectHandle"], HANDLE_A);
    let exports = records_containing(&fixture, "/exports");

    // Re-exporting onto the same path refuses before any request.
    let again = run(&fixture, &tokens);
    assert_eq!(again.exit_code, 2, "stdout: {}", again.stdout);
    assert_eq!(error_of(&again)["code"], "OUTPUT_EXISTS");
    assert_eq!(
        records_containing(&fixture, "/exports").len(),
        exports.len()
    );

    // Without --confirm nothing is sent and no file appears.
    let unconfirmed_path = unique_path(&fixture, "unconfirmed");
    let mut tokens = parts(&["project", "export", "--project", HANDLE_A, "--output"]);
    tokens.push(unconfirmed_path.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let unconfirmed = run(&fixture, &tokens);
    assert_eq!(unconfirmed.exit_code, 2, "stdout: {}", unconfirmed.stdout);
    assert!(!unconfirmed_path.exists());
    assert_eq!(
        records_containing(&fixture, "/exports").len(),
        exports.len()
    );

    // A stale catalog revision is refused by the server before export.
    let stale_path = unique_path(&fixture, "stale");
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        HANDLE_A,
        "--catalog-revision",
        "catalog-r-stale",
        "--confirm",
        "--output",
    ]);
    tokens.push(stale_path.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let stale = run(&fixture, &tokens);
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    assert_eq!(error_of(&stale)["code"], "PROJECT_SCOPE_STALE");
    assert!(!stale_path.exists());

    // An unknown project handle never reaches the export route.
    let unknown_path = unique_path(&fixture, "unknown");
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        "handle-project-z-9999",
        "--confirm",
        "--output",
    ]);
    tokens.push(unknown_path.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let unknown = run(&fixture, &tokens);
    assert_eq!(unknown.exit_code, 7, "stdout: {}", unknown.stdout);
    assert_eq!(error_of(&unknown)["code"], "PROJECT_NOT_FOUND");
    assert!(!unknown_path.exists());

    // Text mode still reports the digest and clean stderr.
    let text_path = unique_path(&fixture, "text-export");
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        HANDLE_C,
        "--confirm",
        "--output",
    ]);
    tokens.push(text_path.to_string_lossy().into_owned());
    let text = run(&fixture, &tokens);
    assert_eq!(text.exit_code, 0, "stdout: {}", text.stdout);
    assert!(text.stdout.contains("SHA-256: "));
    assert!(text.stderr.is_empty());
}

#[test]
fn export_integrity_failure_discards_the_download() {
    let fixture = ready_fixture("transfer-integrity", false, RUNTIME_ID, false);
    let output = unique_path(&fixture, "mismatch");
    let mut tokens = parts(&[
        "project",
        "export",
        "--project",
        HANDLE_B,
        "--confirm",
        "--output",
    ]);
    tokens.push(output.to_string_lossy().into_owned());
    tokens.push("--json".to_string());
    let probe = run(&fixture, &tokens);
    assert_eq!(probe.exit_code, 8, "stdout: {}", probe.stdout);
    assert_eq!(error_of(&probe)["code"], "EXPORT_INTEGRITY_MISMATCH");
    assert!(!output.exists(), "unverified bytes must not be kept");
    let data_root = fixture
        .config
        .roots
        .data_root
        .clone()
        .expect("fixture data root");
    let leftovers: Vec<_> = std::fs::read_dir(&data_root)
        .expect("data root")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".part-"))
        .collect();
    assert!(leftovers.is_empty(), "temporary download must be discarded");
}

#[test]
fn preview_apply_status_cancel_lifecycle() {
    let fixture = ready_fixture("transfer-lifecycle", false, RUNTIME_ID, false);
    let archive = export_archive(&fixture, "lifecycle");
    let bytes = std::fs::read(&archive).expect("archive bytes");
    let mut preview_tokens = parts(&["project", "import", "preview", "--input"]);
    preview_tokens.push(archive.to_string_lossy().into_owned());
    preview_tokens.push("--json".to_string());
    let preview = run(&fixture, &preview_tokens);
    assert_eq!(preview.exit_code, 0, "stdout: {}", preview.stdout);
    let result = result_of(&preview);
    let token = result["importId"]
        .as_str()
        .expect("import token")
        .to_string();
    assert_eq!(result["archiveSha256"], crate::sha256::hex_digest(&bytes));
    assert_eq!(result["sizeBytes"], bytes.len());
    assert_eq!(result["counts"]["namedGraphs"], 5);
    assert_eq!(result["destinationAction"], "add-project");
    assert_eq!(result["verified"], true);
    assert!(
        result["plaintextWarning"]
            .as_str()
            .is_some_and(|w| w.contains("plaintext")),
        "plaintext warning relayed"
    );

    // A pending preview has no completed status yet (server semantics).
    let pending = run(
        &fixture,
        &parts(&["project", "import", "status", &token, "--json"]),
    );
    assert_eq!(pending.exit_code, 7, "stdout: {}", pending.stdout);
    assert_eq!(error_of(&pending)["code"], "IMPORT_NOT_FOUND");

    // Apply without --confirm is a usage refusal and keeps the preview.
    let unconfirmed = run(
        &fixture,
        &parts(&["project", "import", "apply", &token, "--json"]),
    );
    assert_eq!(unconfirmed.exit_code, 2, "stdout: {}", unconfirmed.stdout);
    assert_eq!(
        records_containing(&fixture, "/apply").len(),
        0,
        "no apply request without confirm"
    );

    let applied = run(
        &fixture,
        &parts(&["project", "import", "apply", &token, "--confirm", "--json"]),
    );
    assert_eq!(applied.exit_code, 0, "stdout: {}", applied.stdout);
    let applied_result = result_of(&applied);
    assert_eq!(applied_result["alreadyImported"], false);
    assert_eq!(applied_result["restartRequired"], false);
    assert_eq!(applied_result["projectId"], "alpha");

    let status = run(
        &fixture,
        &parts(&["project", "import", "status", &token, "--json"]),
    );
    assert_eq!(status.exit_code, 0, "stdout: {}", status.stdout);
    assert_eq!(result_of(&status)["status"], "complete");

    // The consumed token cannot be applied a second time.
    let replay = run(
        &fixture,
        &parts(&["project", "import", "apply", &token, "--confirm", "--json"]),
    );
    assert_eq!(replay.exit_code, 7, "stdout: {}", replay.stdout);

    // Previewing the same archive again applies as a duplicate: reported
    // as already imported, and the project exists exactly once.
    let second = run(&fixture, &preview_tokens);
    let token2 = result_of(&second)["importId"]
        .as_str()
        .expect("token2")
        .to_string();
    assert_eq!(result_of(&second)["destinationAction"], "already-imported");
    let duplicate = run(
        &fixture,
        &parts(&["project", "import", "apply", &token2, "--confirm", "--json"]),
    );
    assert_eq!(duplicate.exit_code, 0, "stdout: {}", duplicate.stdout);
    assert_eq!(result_of(&duplicate)["alreadyImported"], true);
    assert_eq!(
        fixture
            .api
            .transfer_store()
            .lock()
            .expect("transfer store")
            .applied_projects(),
        vec!["alpha".to_string()]
    );

    // Cancel discards a pending preview; it can no longer be applied.
    let third = run(&fixture, &preview_tokens);
    let token3 = result_of(&third)["importId"]
        .as_str()
        .expect("token3")
        .to_string();
    let cancelled = run(
        &fixture,
        &parts(&["project", "import", "cancel", &token3, "--json"]),
    );
    assert_eq!(cancelled.exit_code, 0, "stdout: {}", cancelled.stdout);
    assert_eq!(result_of(&cancelled)["cancelled"], true);
    let after_cancel = run(
        &fixture,
        &parts(&["project", "import", "apply", &token3, "--confirm", "--json"]),
    );
    assert_eq!(after_cancel.exit_code, 7, "stdout: {}", after_cancel.stdout);
    assert_eq!(error_of(&after_cancel)["code"], "IMPORT_NOT_FOUND");

    // Text rendering shows the token and the plaintext warning.
    let text = run(
        &fixture,
        &parts(&[
            "project",
            "import",
            "preview",
            "--input",
            &archive.to_string_lossy(),
        ]),
    );
    assert_eq!(text.exit_code, 0, "stdout: {}", text.stdout);
    assert!(text.stdout.contains("plaintext"), "text: {}", text.stdout);
    assert!(text.stderr.is_empty());
}

#[test]
fn corrupt_foreign_and_misscoped_refusals_write_nothing() {
    let fixture = ready_fixture("transfer-refusals", false, RUNTIME_ID, false);
    let archive = export_archive(&fixture, "refusals");
    let previews_before = records_containing(&fixture, "POST /v1/imports/previews ").len();

    let corrupt = unique_path(&fixture, "corrupt");
    std::fs::write(&corrupt, b"this is not an archive").expect("corrupt fixture");
    let probe = run(
        &fixture,
        &parts(&[
            "project",
            "import",
            "preview",
            "--input",
            &corrupt.to_string_lossy(),
            "--json",
        ]),
    );
    assert_eq!(probe.exit_code, 7, "stdout: {}", probe.stdout);
    assert_eq!(error_of(&probe)["code"], "IMPORT_PACKAGE_INVALID");

    let empty = unique_path(&fixture, "empty");
    std::fs::write(&empty, b"").expect("empty fixture");
    let before = records_containing(&fixture, "POST /v1/imports/previews ").len();
    let probe = run(
        &fixture,
        &parts(&[
            "project",
            "import",
            "preview",
            "--input",
            &empty.to_string_lossy(),
            "--json",
        ]),
    );
    assert_eq!(probe.exit_code, 7, "stdout: {}", probe.stdout);
    assert_eq!(error_of(&probe)["code"], "IMPORT_PACKAGE_INVALID");
    assert_eq!(
        records_containing(&fixture, "POST /v1/imports/previews ").len(),
        before,
        "empty archive refused before upload"
    );

    let missing = unique_path(&fixture, "missing");
    let probe = run(
        &fixture,
        &parts(&[
            "project",
            "import",
            "preview",
            "--input",
            &missing.to_string_lossy(),
            "--json",
        ]),
    );
    assert_eq!(probe.exit_code, 2, "stdout: {}", probe.stdout);
    assert_eq!(error_of(&probe)["code"], "INPUT_READ_FAILED");

    // Import has no destination project yet, so --project is foreign.
    let probe = run(
        &fixture,
        &parts(&[
            "project",
            "import",
            "preview",
            "--project",
            HANDLE_A,
            "--input",
            &archive.to_string_lossy(),
            "--json",
        ]),
    );
    assert_eq!(probe.exit_code, 2, "stdout: {}", probe.stdout);
    assert_eq!(
        records_containing(&fixture, "POST /v1/imports/previews ").len(),
        previews_before + 1,
        "only the corrupt preview reached the server"
    );

    // A preview owned by another actor is invisible to status/apply/cancel.
    let bytes = std::fs::read(&archive).expect("archive bytes");
    fixture
        .api
        .transfer_store()
        .lock()
        .expect("transfer store")
        .seed_foreign_preview("import-token-foreign", &bytes);
    for words in [
        parts(&[
            "project",
            "import",
            "status",
            "import-token-foreign",
            "--json",
        ]),
        parts(&[
            "project",
            "import",
            "apply",
            "import-token-foreign",
            "--confirm",
            "--json",
        ]),
        parts(&[
            "project",
            "import",
            "cancel",
            "import-token-foreign",
            "--json",
        ]),
    ] {
        let run = run(&fixture, &words);
        assert_eq!(run.exit_code, 7, "stdout: {}", run.stdout);
        assert_eq!(error_of(&run)["code"], "IMPORT_NOT_FOUND");
    }
    assert!(
        fixture
            .api
            .transfer_store()
            .lock()
            .expect("transfer store")
            .applied_projects()
            .is_empty(),
        "foreign apply must not create the project"
    );
}

#[test]
fn transfer_results_survive_restart() {
    let mut fixture = ready_fixture("transfer-restart", false, RUNTIME_ID, false);
    let archive = export_archive(&fixture, "restart");
    let mut preview_tokens = parts(&["project", "import", "preview", "--input"]);
    preview_tokens.push(archive.to_string_lossy().into_owned());
    preview_tokens.push("--json".to_string());
    let token = result_of(&run(&fixture, &preview_tokens))["importId"]
        .as_str()
        .expect("token")
        .to_string();
    let applied = run(
        &fixture,
        &parts(&["project", "import", "apply", &token, "--confirm", "--json"]),
    );
    assert_eq!(applied.exit_code, 0, "stdout: {}", applied.stdout);

    fixture.api.restart();
    fixture.config.api_port = fixture.api.port();
    let status = run(
        &fixture,
        &parts(&["project", "import", "status", &token, "--json"]),
    );
    assert_eq!(status.exit_code, 0, "stdout: {}", status.stdout);
    assert_eq!(result_of(&status)["status"], "complete");
    let list = run(&fixture, &parts(&["project", "list", "--json"]));
    assert_eq!(list.exit_code, 0, "stdout: {}", list.stdout);
}
