//! Note-command fixture tests against the fake runtime: draft lifecycle
//! with idempotent replay and optimistic revision, capture with explicit
//! Unicode spans, assist read-only surfacing, and the stale, malformed and
//! cross-project refusals. The fake enforces scoped-intent and note-store
//! semantics mirroring the server; the client contract under test is argv,
//! headers, bodies, envelopes and exit codes.
use super::{execute, ExecResult};
use crate::fake_runtime_tests::{document, ready_fixture, Fixture, HANDLE_A, HANDLE_B, RUNTIME_ID};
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

fn chars(text: &str) -> usize {
    text.chars().count()
}

fn result_of(run: &ExecResult) -> Value {
    let body = document(run);
    assert_eq!(body["ok"], true, "stdout: {}", run.stdout);
    body["result"].clone()
}

#[test]
fn draft_lifecycle_replay_update_commit_and_isolation() {
    let fixture = ready_fixture("notes-draft", false, RUNTIME_ID, false);
    let first = "Xác nhận địa chỉ 🚀";
    let second = "Nguy cơ hết hạn.";
    let create_body = json!({
        "title": "Ghi chú tiếng Việt",
        "items": [
            {"itemType": "task", "content": first},
            {"itemType": "risk", "content": second},
        ],
    });

    let created = run_json(
        &fixture,
        "create-a",
        &[
            "note",
            "draft",
            "create",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "draft-a-1",
        ],
        Some(&create_body),
    );
    assert_eq!(created.exit_code, 0, "stdout: {}", created.stdout);
    let created = result_of(&created);
    let draft_a = created["draftHandle"]
        .as_str()
        .expect("draft handle")
        .to_string();
    assert!(draft_a.starts_with("draft-h-"), "{draft_a}");
    assert_eq!(created["revision"], 1);
    assert_eq!(created["title"], "Ghi chú tiếng Việt");
    assert_eq!(created["rawText"], format!("{first}\n{second}"));
    assert_eq!(created["items"][0]["endOffset"], chars(first));
    assert_eq!(created["items"][1]["startOffset"], chars(first) + 1);
    assert_eq!(
        created["items"][1]["endOffset"],
        chars(first) + 1 + chars(second)
    );

    // Idempotent replay: the same key and body return the same draft.
    let replay = run_json(
        &fixture,
        "create-a-replay",
        &[
            "note",
            "draft",
            "create",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "draft-a-1",
        ],
        Some(&create_body),
    );
    assert_eq!(replay.exit_code, 0, "stdout: {}", replay.stdout);
    let replay = result_of(&replay);
    assert_eq!(replay["draftHandle"], draft_a);
    assert_eq!(replay["revision"], 1);
    assert!(replay["committedNoteHandle"].is_null());

    // Only the wrapper envelope key matters for a second project: the same
    // command in project B is a different draft, invisible from A.
    let created_b = run_json(
        &fixture,
        "create-b",
        &[
            "note",
            "draft",
            "create",
            "--project",
            HANDLE_B,
            "--idempotency-key",
            "draft-b-1",
        ],
        Some(&create_body),
    );
    assert_eq!(created_b.exit_code, 0, "stdout: {}", created_b.stdout);
    let draft_b = result_of(&created_b)["draftHandle"]
        .as_str()
        .expect("draft b")
        .to_string();
    assert_ne!(draft_a, draft_b);

    let listed_a = run_json(
        &fixture,
        "list-a",
        &["note", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed_a.exit_code, 0, "stdout: {}", listed_a.stdout);
    let listed_a = result_of(&listed_a);
    let handles_a: Vec<&str> = listed_a["drafts"]
        .as_array()
        .expect("drafts")
        .iter()
        .filter_map(|draft| draft["draftHandle"].as_str())
        .collect();
    assert_eq!(handles_a, vec![draft_a.as_str()], "stdout: {listed_a}");

    let shown = run_json(
        &fixture,
        "show-a",
        &["note", "draft", "show", &draft_a, "--project", HANDLE_A],
        None,
    );
    assert_eq!(shown.exit_code, 0, "stdout: {}", shown.stdout);
    assert_eq!(result_of(&shown)["title"], "Ghi chú tiếng Việt");

    // Optimistic revision: update at revision 1 succeeds, replaying the
    // same expected revision is then stale and writes nothing.
    let update_body = json!({
        "title": "Ghi chú đã sửa",
        "items": [{"itemType": "task", "content": "Đã sửa nội dung."}],
    });
    let updated = run_json(
        &fixture,
        "update-a",
        &[
            "note",
            "draft",
            "update",
            &draft_a,
            "--project",
            HANDLE_A,
            "--revision",
            "1",
        ],
        Some(&update_body),
    );
    assert_eq!(updated.exit_code, 0, "stdout: {}", updated.stdout);
    let updated = result_of(&updated);
    assert_eq!(updated["revision"], 2);
    assert_eq!(updated["title"], "Ghi chú đã sửa");

    let stale = run_json(
        &fixture,
        "update-a-stale",
        &[
            "note",
            "draft",
            "update",
            &draft_a,
            "--project",
            HANDLE_A,
            "--revision",
            "1",
        ],
        Some(&update_body),
    );
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    let stale_body = document(&stale);
    assert_eq!(stale_body["error"]["code"], "NOTE_DRAFT_CONFLICT");
    assert!(stale_body["requestId"]
        .as_str()
        .is_some_and(|id| !id.is_empty()));

    let reshown = run_json(
        &fixture,
        "show-a-after-stale",
        &["note", "draft", "show", &draft_a, "--project", HANDLE_A],
        None,
    );
    assert_eq!(result_of(&reshown)["revision"], 2);

    // The --if-match alias is accepted for the same purpose.
    let updated_again = run_json(
        &fixture,
        "update-a-ifmatch",
        &[
            "note",
            "draft",
            "update",
            &draft_a,
            "--project",
            HANDLE_A,
            "--if-match",
            "2",
        ],
        Some(&update_body),
    );
    assert_eq!(
        updated_again.exit_code, 0,
        "stdout: {}",
        updated_again.stdout
    );
    assert_eq!(result_of(&updated_again)["revision"], 3);

    let committed = run_json(
        &fixture,
        "commit-a",
        &[
            "note",
            "draft",
            "commit",
            &draft_a,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "commit-a-1",
        ],
        None,
    );
    assert_eq!(committed.exit_code, 0, "stdout: {}", committed.stdout);
    let committed = result_of(&committed);
    assert_eq!(committed["draftStatus"], "committed");
    let note_handle = committed["committedNoteHandle"]
        .as_str()
        .expect("committed note handle")
        .to_string();
    assert!(note_handle.starts_with("note-h-"), "{note_handle}");

    // Recommit is a replay of the same committed draft, not a second note.
    let recommitted = run_json(
        &fixture,
        "commit-a-again",
        &[
            "note",
            "draft",
            "commit",
            &draft_a,
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "commit-a-2",
        ],
        None,
    );
    assert_eq!(recommitted.exit_code, 0, "stdout: {}", recommitted.stdout);
    assert_eq!(result_of(&recommitted)["committedNoteHandle"], note_handle);

    let detail = run_json(
        &fixture,
        "note-show-a",
        &["note", "show", &note_handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(detail.exit_code, 0, "stdout: {}", detail.stdout);
    let detail = result_of(&detail);
    assert_eq!(detail["title"], "Ghi chú đã sửa");
    assert_eq!(detail["rawText"], "Đã sửa nội dung.");

    // The same note handle in project B does not exist there.
    let cross = run_json(
        &fixture,
        "note-show-b",
        &["note", "show", &note_handle, "--project", HANDLE_B],
        None,
    );
    assert_eq!(cross.exit_code, 7, "stdout: {}", cross.stdout);
    assert_eq!(document(&cross)["error"]["code"], "RESOURCE_NOT_FOUND");

    let listed_after = run_json(
        &fixture,
        "list-a-after",
        &["note", "list", "--project", HANDLE_A],
        None,
    );
    let listed_after = result_of(&listed_after);
    assert_eq!(
        listed_after["committed"]
            .as_array()
            .expect("committed")
            .len(),
        1
    );
    assert_eq!(listed_after["committed"][0]["handle"], note_handle);
}

#[test]
fn capture_spans_replay_malformed_no_write_and_assist_read_only() {
    let fixture = ready_fixture("notes-capture", false, RUNTIME_ID, false);
    let first = "Xác nhận địa chỉ.";
    let second = "Nguy cơ hết hạn 🚀?";
    let raw_text = format!("{first}\n{second}");
    let capture_body = json!({
        "title": "Chụp ghi chú",
        "rawText": raw_text,
        "segments": [
            {"type": "requirement", "startOffset": 0, "endOffset": chars(first), "text": first},
            {"type": "risk", "startOffset": chars(first) + 1, "endOffset": chars(first) + 1 + chars(second), "text": second},
        ],
    });

    let captured = run_json(
        &fixture,
        "capture-a",
        &[
            "note",
            "capture",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "capture-1",
        ],
        Some(&capture_body),
    );
    assert_eq!(captured.exit_code, 0, "stdout: {}", captured.stdout);
    let captured = result_of(&captured);
    let note_id = captured["note"]["id"]
        .as_str()
        .expect("note id")
        .to_string();
    assert_eq!(
        captured["candidates"].as_array().expect("candidates").len(),
        2
    );
    assert_eq!(captured["candidates"][0]["status"], "extracted");

    let replay = run_json(
        &fixture,
        "capture-a-replay",
        &[
            "note",
            "capture",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "capture-1",
        ],
        Some(&capture_body),
    );
    assert_eq!(replay.exit_code, 0, "stdout: {}", replay.stdout);
    assert_eq!(result_of(&replay)["note"]["id"], note_id);

    // A segment whose text does not equal its source range is refused by
    // the server before capture, and nothing new is stored.
    let bad_body = json!({
        "rawText": raw_text,
        "segments": [
            {"type": "requirement", "startOffset": 0, "endOffset": 3, "text": "Sai"},
        ],
    });
    let bad = run_json(
        &fixture,
        "capture-bad",
        &[
            "note",
            "capture",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "capture-bad",
        ],
        Some(&bad_body),
    );
    assert_eq!(bad.exit_code, 7, "stdout: {}", bad.stdout);
    assert_eq!(document(&bad)["error"]["code"], "INVALID_REQUEST");

    // A stale catalog revision is refused before the capture handler runs.
    let stale = run_json(
        &fixture,
        "capture-stale",
        &[
            "note",
            "capture",
            "--project",
            HANDLE_A,
            "--catalog-revision",
            "catalog-r-stale0000000000000000000",
            "--idempotency-key",
            "capture-stale",
        ],
        Some(&capture_body),
    );
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    assert_eq!(document(&stale)["error"]["code"], "PROJECT_SCOPE_STALE");

    let listed = run_json(
        &fixture,
        "list-after-capture",
        &["note", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    let listed = result_of(&listed);
    assert_eq!(listed["committed"].as_array().expect("committed").len(), 1);
    assert_eq!(listed["committed"][0]["title"], "Chụp ghi chú");
    let committed_handle = listed["committed"][0]["handle"]
        .as_str()
        .expect("handle")
        .to_string();

    let detail = run_json(
        &fixture,
        "capture-detail",
        &["note", "show", &committed_handle, "--project", HANDLE_A],
        None,
    );
    assert_eq!(detail.exit_code, 0, "stdout: {}", detail.stdout);
    assert_eq!(result_of(&detail)["rawText"], raw_text);

    // Assist surfaces server proposals only: it creates no draft and no
    // note, and an empty text abstains explicitly.
    let assist_body = json!({"title": "Hỗ trợ", "rawText": "Cần xác nhận địa chỉ."});
    let assist = run_json(
        &fixture,
        "assist-a",
        &["note", "assist", "--project", HANDLE_A],
        Some(&assist_body),
    );
    assert_eq!(assist.exit_code, 0, "stdout: {}", assist.stdout);
    let assist = result_of(&assist);
    assert_eq!(assist["status"], "proposed");
    assert_eq!(assist["proposals"].as_array().expect("proposals").len(), 1);
    assert_eq!(assist["proposals"][0]["content"], "Cần xác nhận địa chỉ.");

    let abstain_body = json!({"rawText": "\n"});
    let abstained = run_json(
        &fixture,
        "assist-abstain",
        &["note", "assist", "--project", HANDLE_A],
        Some(&abstain_body),
    );
    assert_eq!(abstained.exit_code, 0, "stdout: {}", abstained.stdout);
    let abstained = result_of(&abstained);
    assert_eq!(abstained["status"], "abstained");
    assert_eq!(
        abstained["proposals"].as_array().expect("proposals").len(),
        0
    );

    let listed_after = run_json(
        &fixture,
        "list-after-assist",
        &["note", "list", "--project", HANDLE_A],
        None,
    );
    let listed_after = result_of(&listed_after);
    assert_eq!(listed_after["drafts"].as_array().expect("drafts").len(), 0);
    assert_eq!(
        listed_after["committed"]
            .as_array()
            .expect("committed")
            .len(),
        1
    );
}

#[test]
fn wrapped_dto_and_malformed_json_never_write() {
    let fixture = ready_fixture("notes-wrap", false, RUNTIME_ID, false);
    let wrapped = json!({
        "apiVersion": 1,
        "idempotencyKey": "wrap-1",
        "body": {
            "title": "Bao gói",
            "items": [{"itemType": "question", "content": "Còn thiếu gì?"}],
        },
    });
    let created = run_json(
        &fixture,
        "wrap-create",
        &["note", "draft", "create", "--project", HANDLE_A],
        Some(&wrapped),
    );
    assert_eq!(created.exit_code, 0, "stdout: {}", created.stdout);
    let draft_handle = result_of(&created)["draftHandle"]
        .as_str()
        .expect("wrapped draft handle")
        .to_string();

    // Syntactically malformed JSON is refused by the client (exit 2)
    // before any request reaches the API, so nothing can be written.
    let root = fixture.config.roots.data_root.clone().expect("data root");
    let bad_path = root.join("malformed.json");
    std::fs::write(&bad_path, "{not json").expect("malformed input");
    let mut tokens: Vec<OsString> = ["note", "draft", "create", "--project", HANDLE_A]
        .iter()
        .map(OsString::from)
        .collect();
    tokens.push(OsString::from("--input"));
    tokens.push(bad_path.into_os_string());
    tokens.push(OsString::from("--json"));
    let before = fixture.api.records().len();
    let malformed = execute(&tokens, &fixture.config);
    assert_eq!(malformed.exit_code, 2, "stdout: {}", malformed.stdout);
    assert_eq!(document(&malformed)["error"]["code"], "INPUT_INVALID");
    let after = fixture.api.records();
    assert_eq!(
        after.len(),
        before,
        "malformed input must not reach the API: {after:?}"
    );

    // A semantically malformed DTO (valid JSON, wrong shape) reaches the
    // server, which refuses it without writing a draft.
    let bad_dto = json!({"items": [{"itemType": "task", "content": "Thiếu tiêu đề"}]});
    let refused = run_json(
        &fixture,
        "bad-dto",
        &[
            "note",
            "draft",
            "create",
            "--project",
            HANDLE_A,
            "--idempotency-key",
            "bad-dto-1",
        ],
        Some(&bad_dto),
    );
    assert_eq!(refused.exit_code, 7, "stdout: {}", refused.stdout);

    let listed = run_json(
        &fixture,
        "wrap-list",
        &["note", "list", "--project", HANDLE_A],
        None,
    );
    let listed = result_of(&listed);
    assert_eq!(listed["drafts"].as_array().expect("drafts").len(), 1);
    assert_eq!(listed["drafts"][0]["draftHandle"], draft_handle);
}
