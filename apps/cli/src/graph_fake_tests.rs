//! Graph and question-command fixture tests against the fake runtime: two
//! projects with evidence, an empty project, finite page and depth limits,
//! grounded citations, and the empty/stale/abstained/unavailable outcomes
//! kept distinct. The fake mirrors the server projection contracts; the
//! client contract under test is argv, scoped headers, envelopes, state
//! fields, and exit codes.
use super::{execute, ExecResult};
use crate::fake_runtime_tests::{
    document, ready_fixture, Fixture, HANDLE_A, HANDLE_B, HANDLE_C, REVISION, RUNTIME_ID,
};
use crate::graph_fake_api::{NODE_ALPHA, NODE_BETA, NODE_BRAVO, NODE_DOWN, NODE_GAMMA, NODE_STALE};
use serde_json::{json, Value};
use std::ffi::OsString;
use std::time::{SystemTime, UNIX_EPOCH};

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

#[test]
fn graph_projection_neighbors_pagination_and_isolation() {
    let fixture = ready_fixture("graph-projection", false, RUNTIME_ID, false);

    let listed = run_json(
        &fixture,
        "list-a",
        &["graph", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    let listed = result_of(&listed);
    assert_eq!(listed["state"], "available");
    assert_eq!(listed["projectHandle"], HANDLE_A);
    assert_eq!(listed["catalogRevision"], REVISION);
    assert_eq!(listed["scope"]["catalogRevision"], REVISION);
    assert_eq!(listed["sourceRevision"], "source-a-1");
    assert_eq!(listed["stale"], false);
    let labels: Vec<&str> = listed["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .filter_map(|node| node.get("label").and_then(Value::as_str))
        .collect();
    assert!(labels.contains(&"Yêu cầu Alpha"), "{labels:?}");
    assert_eq!(listed["nodes"].as_array().expect("nodes").len(), 3);
    assert_eq!(listed["edges"].as_array().expect("edges").len(), 2);
    assert!(
        fixture
            .api
            .records()
            .iter()
            .any(|record| record.contains(HANDLE_A) && record.contains("/graph?")),
        "{:?}",
        fixture.api.records()
    );

    // A bare `graph show` reads the same finite projection.
    let shown = run_json(
        &fixture,
        "show-a",
        &["graph", "show", "--project", HANDLE_A],
        None,
    );
    assert_eq!(shown.exit_code, 0, "stdout: {}", shown.stdout);
    assert_eq!(result_of(&shown)["nodes"], listed["nodes"]);

    // Page limits are explicit and reported back.
    let paged = run_json(
        &fixture,
        "page-a",
        &[
            "graph",
            "list",
            "--project",
            HANDLE_A,
            "--node-limit",
            "2",
            "--edge-limit",
            "1",
        ],
        None,
    );
    assert_eq!(paged.exit_code, 0, "stdout: {}", paged.stdout);
    let paged = result_of(&paged);
    assert_eq!(paged["nodes"].as_array().expect("nodes").len(), 2);
    assert_eq!(paged["page"]["hasMore"], true);
    assert_eq!(paged["page"]["nodeLimit"], 2);
    assert_eq!(paged["page"]["edgeLimit"], 1);

    // Project B sees only its own nodes.
    let listed_b = run_json(
        &fixture,
        "list-b",
        &["graph", "list", "--project", HANDLE_B],
        None,
    );
    assert_eq!(listed_b.exit_code, 0, "stdout: {}", listed_b.stdout);
    let listed_b = result_of(&listed_b);
    assert_eq!(listed_b["sourceRevision"], "source-b-1");
    let handles_b: Vec<&str> = listed_b["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .filter_map(|node| node.get("handle").and_then(Value::as_str))
        .collect();
    assert!(handles_b.contains(&NODE_BRAVO), "{handles_b:?}");
    assert!(!handles_b.contains(&NODE_ALPHA), "{handles_b:?}");

    // Node detail cites its relations and evidence strings.
    let detail = run_json(
        &fixture,
        "node-a",
        &["graph", "show", NODE_ALPHA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(detail.exit_code, 0, "stdout: {}", detail.stdout);
    let detail = result_of(&detail);
    assert_eq!(detail["label"], "Yêu cầu Alpha");
    assert_eq!(detail["projectHandle"], HANDLE_A);
    assert_eq!(detail["freshness"], "available");
    assert_eq!(detail["relations"][0]["peerHandle"], NODE_BETA);
    assert!(
        detail["evidence"]
            .as_array()
            .expect("evidence")
            .iter()
            .any(|item| item.as_str() == Some("Dùng MFA")),
        "{}",
        detail["evidence"]
    );

    // The same node handle under the other project is not found there.
    let foreign = run_json(
        &fixture,
        "node-foreign",
        &["graph", "show", NODE_ALPHA, "--project", HANDLE_B],
        None,
    );
    assert_eq!(foreign.exit_code, 7, "stdout: {}", foreign.stdout);
    assert_eq!(error_of(&foreign)["code"], "RESOURCE_NOT_FOUND");

    // Neighbors: one finite hop around the center node.
    let neighbors = run_json(
        &fixture,
        "neighbors-a",
        &[
            "graph",
            "neighbors",
            NODE_BETA,
            "--project",
            HANDLE_A,
            "--depth",
            "1",
        ],
        None,
    );
    assert_eq!(neighbors.exit_code, 0, "stdout: {}", neighbors.stdout);
    let neighbors = result_of(&neighbors);
    assert_eq!(neighbors["nodeHandle"], NODE_BETA);
    assert_eq!(neighbors["depth"], 1);
    assert_eq!(neighbors["state"], "available");
    assert_eq!(neighbors["edges"].as_array().expect("edges").len(), 2);

    // Deeper traversal and out-of-range limits are refused before any call.
    let before = fixture.api.records().len();
    let deep = run_json(
        &fixture,
        "deep-a",
        &[
            "graph",
            "neighbors",
            NODE_BETA,
            "--project",
            HANDLE_A,
            "--depth",
            "2",
        ],
        None,
    );
    assert_eq!(deep.exit_code, 2, "stdout: {}", deep.stdout);
    assert_eq!(error_of(&deep)["code"], "USAGE_ERROR");
    let zero = run_json(
        &fixture,
        "zero-a",
        &["graph", "list", "--project", HANDLE_A, "--node-limit", "0"],
        None,
    );
    assert_eq!(zero.exit_code, 2, "stdout: {}", zero.stdout);
    assert_eq!(fixture.api.records().len(), before);
}

#[test]
fn graph_evidence_lifecycle_empty_stale_and_unavailable_are_distinct() {
    let fixture = ready_fixture("graph-links", false, RUNTIME_ID, false);

    let evidence = run_json(
        &fixture,
        "evidence-a",
        &["graph", "evidence", NODE_ALPHA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(evidence.exit_code, 0, "stdout: {}", evidence.stdout);
    let evidence = result_of(&evidence);
    assert_eq!(evidence["state"], "available");
    assert_eq!(evidence["nodeHandle"], NODE_ALPHA);
    assert_eq!(evidence["sourceRevision"], Value::Null);
    assert_eq!(evidence["catalogRevision"], REVISION);
    assert_eq!(evidence["items"].as_array().expect("items").len(), 2);
    assert_eq!(evidence["items"][0]["sourceHandle"], "note-h-a-src-1");
    assert_eq!(evidence["items"][0]["evidenceText"], "Dùng MFA");
    assert_eq!(evidence["items"][0]["startOffset"], 0);
    assert_eq!(evidence["items"][0]["endOffset"], 7);

    // A node without evidence is an explicit empty outcome, not an error.
    let empty_evidence = run_json(
        &fixture,
        "evidence-empty",
        &["graph", "evidence", NODE_GAMMA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(
        empty_evidence.exit_code, 0,
        "stdout: {}",
        empty_evidence.stdout
    );
    let empty_evidence = result_of(&empty_evidence);
    assert_eq!(empty_evidence["state"], "empty");
    assert_eq!(empty_evidence["items"].as_array().expect("items").len(), 0);

    let lifecycle = run_json(
        &fixture,
        "lifecycle-a",
        &["graph", "lifecycle", NODE_ALPHA, "--project", HANDLE_A],
        None,
    );
    assert_eq!(lifecycle.exit_code, 0, "stdout: {}", lifecycle.stdout);
    let lifecycle = result_of(&lifecycle);
    assert_eq!(lifecycle["state"], "available");
    assert_eq!(lifecycle["items"][0]["state"], "asserted");
    assert_eq!(lifecycle["items"][0]["sourceRevision"], "source-a-1");

    // Stale projection pin: exit 6, distinct code, correlation kept.
    let stale_pin = run_json(
        &fixture,
        "stale-pin",
        &[
            "graph",
            "list",
            "--project",
            HANDLE_A,
            "--projection-revision",
            "proj-r-old-9999",
        ],
        None,
    );
    assert_eq!(stale_pin.exit_code, 6, "stdout: {}", stale_pin.stdout);
    let stale_doc = document(&stale_pin);
    assert!(
        stale_doc["requestId"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "{}",
        stale_doc
    );
    let stale_pin = error_of(&stale_pin);
    assert_eq!(stale_pin["code"], "GRAPH_PROJECTION_STALE");
    assert_eq!(stale_pin["exitCode"], 6);
    assert!(
        stale_pin["message"]
            .as_str()
            .expect("message")
            .contains("stale"),
        "{}",
        stale_pin["message"]
    );

    // Stale catalog binding: exit 6 through the scoped-intent refusal.
    let stale_catalog = run_json(
        &fixture,
        "stale-catalog",
        &[
            "graph",
            "list",
            "--project",
            HANDLE_A,
            "--catalog-revision",
            "catalog-r-stale-9999",
        ],
        None,
    );
    assert_eq!(
        stale_catalog.exit_code, 6,
        "stdout: {}",
        stale_catalog.stdout
    );
    assert_eq!(error_of(&stale_catalog)["code"], "PROJECT_SCOPE_STALE");

    // A stale node link agrees with the projection-stale outcome.
    let stale_link = run_json(
        &fixture,
        "stale-link",
        &["graph", "evidence", NODE_STALE, "--project", HANDLE_A],
        None,
    );
    assert_eq!(stale_link.exit_code, 6, "stdout: {}", stale_link.stdout);
    assert_eq!(error_of(&stale_link)["code"], "GRAPH_PROJECTION_STALE");

    // Unavailable core: exit 8, never conflated with empty or stale.
    let down = run_json(
        &fixture,
        "down-node",
        &["graph", "show", NODE_DOWN, "--project", HANDLE_A],
        None,
    );
    assert_eq!(down.exit_code, 8, "stdout: {}", down.stdout);
    let down_error = error_of(&down);
    assert_eq!(down_error["code"], "SEMANTIC_CONTRACT_UNAVAILABLE");
    assert_eq!(down_error["exitCode"], 8);
}

#[test]
fn empty_graph_project_is_success_with_explicit_state() {
    let fixture = ready_fixture("graph-empty", false, RUNTIME_ID, false);

    let listed = run_json(
        &fixture,
        "list-c",
        &["graph", "list", "--project", HANDLE_C],
        None,
    );
    assert_eq!(listed.exit_code, 0, "stdout: {}", listed.stdout);
    let listed = result_of(&listed);
    assert_eq!(listed["state"], "empty");
    assert_eq!(listed["graphState"], "empty");
    assert_eq!(listed["nodes"].as_array().expect("nodes").len(), 0);
    assert_eq!(listed["edges"].as_array().expect("edges").len(), 0);
    assert_eq!(listed["sourceRevision"], "source-c-1");

    let text = run_parts(&fixture, &["graph", "list", "--project", HANDLE_C]);
    assert_eq!(text.exit_code, 0, "stdout: {}", text.stdout);
    assert!(
        text.stdout.contains("Graph is empty for this project"),
        "{}",
        text.stdout
    );

    // A node from project A is not visible in the empty project.
    let foreign = run_json(
        &fixture,
        "node-in-c",
        &["graph", "show", NODE_ALPHA, "--project", HANDLE_C],
        None,
    );
    assert_eq!(foreign.exit_code, 7, "stdout: {}", foreign.stdout);
    assert_eq!(error_of(&foreign)["code"], "RESOURCE_NOT_FOUND");
}

#[test]
fn qa_grounded_citations_isolation_and_abstention() {
    let fixture = ready_fixture("qa-grounded", false, RUNTIME_ID, false);

    let answer = run_json(
        &fixture,
        "ask-a",
        &[
            "qa",
            "ask",
            "What are the current requirements?",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(answer.exit_code, 0, "stdout: {}", answer.stdout);
    let answer = result_of(&answer);
    assert_eq!(answer["state"], "answered");
    assert_eq!(answer["abstained"], false);
    assert_eq!(answer["complete"], true);
    assert_eq!(answer["projectHandle"], HANDLE_A);
    assert_eq!(answer["catalogRevision"], REVISION);
    assert_eq!(answer["meta"]["sourceRevision"], "source-a-1");
    assert_eq!(answer["facts"][0]["label"], "Use MFA");
    assert_eq!(answer["facts"][0]["citationIds"][0], "cite-a-1");
    assert_eq!(answer["citations"][0]["sourceId"], "note-h-a-src-1");
    assert_eq!(
        answer["citations"][0]["evidenceText"],
        "Dùng MFA cho mọi tài khoản"
    );
    assert!(
        fixture
            .api
            .records()
            .iter()
            .any(|record| record.contains("POST /v1/project-context/answers")
                && record.contains(HANDLE_A)),
        "{:?}",
        fixture.api.records()
    );

    // The same question in project B abstains: A evidence never leaks.
    let abstained_b = run_json(
        &fixture,
        "ask-b",
        &[
            "qa",
            "ask",
            "What are the current requirements?",
            "--project",
            HANDLE_B,
        ],
        None,
    );
    assert_eq!(abstained_b.exit_code, 0, "stdout: {}", abstained_b.stdout);
    let abstained_b = result_of(&abstained_b);
    assert_eq!(abstained_b["state"], "abstained");
    assert_eq!(abstained_b["abstained"], true);
    assert_eq!(abstained_b["complete"], false);
    assert_eq!(
        abstained_b["citations"]
            .as_array()
            .expect("citations")
            .len(),
        0
    );
    assert_eq!(abstained_b["warnings"][0], "no_evidence");
    assert_eq!(abstained_b["meta"]["sourceRevision"], "source-b-1");

    // Project B grounds its own question with its own citation.
    let answer_b = run_json(
        &fixture,
        "ask-b-bravo",
        &["ask", "Bravo requirements?", "--project", HANDLE_B],
        None,
    );
    assert_eq!(answer_b.exit_code, 0, "stdout: {}", answer_b.stdout);
    let answer_b = result_of(&answer_b);
    assert_eq!(answer_b["state"], "answered");
    assert_eq!(answer_b["citations"][0]["sourceId"], "note-h-b-src-1");

    // Unicode questions round-trip through --input and positional text.
    let via_input = run_json(
        &fixture,
        "ask-input",
        &["qa", "ask", "--project", HANDLE_A],
        Some(&json!({"question": "Yêu cầu MFA 🚀 là gì?", "limit": 10})),
    );
    assert_eq!(via_input.exit_code, 0, "stdout: {}", via_input.stdout);
    let via_input = result_of(&via_input);
    assert_eq!(via_input["state"], "answered");
    assert_eq!(via_input["query"]["parameters"]["limit"], 10);
    assert_eq!(
        via_input["citations"][0]["evidenceText"],
        "Dùng MFA cho mọi tài khoản"
    );

    let via_flag = run_json(
        &fixture,
        "ask-flag",
        &[
            "qa",
            "ask",
            "--question",
            "Any MFA requirements?",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(via_flag.exit_code, 0, "stdout: {}", via_flag.stdout);
    assert_eq!(result_of(&via_flag)["state"], "answered");

    // Conflicting question sources refuse before any request.
    let before = fixture.api.records().len();
    let conflict = run_json(
        &fixture,
        "ask-conflict",
        &[
            "qa",
            "ask",
            "Positional question?",
            "--question",
            "Flag question?",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(conflict.exit_code, 2, "stdout: {}", conflict.stdout);
    assert_eq!(fixture.api.records().len(), before);

    // Malformed input is exit 2 with no request issued.
    let malformed = run_raw_input(
        &fixture,
        "ask-bad",
        &["qa", "ask", "--project", HANDLE_A],
        "{not json",
    );
    assert_eq!(malformed.exit_code, 2, "stdout: {}", malformed.stdout);
    assert_eq!(error_of(&malformed)["code"], "INPUT_INVALID");
    assert_eq!(fixture.api.records().len(), before);

    // A missing question refuses without falling back to any selection.
    let missing = run_json(
        &fixture,
        "ask-missing",
        &["qa", "ask", "--project", HANDLE_A],
        None,
    );
    assert_eq!(missing.exit_code, 2, "stdout: {}", missing.stdout);
    assert_eq!(fixture.api.records().len(), before);

    // Stale and unavailable answers are distinct error exits.
    let stale = run_json(
        &fixture,
        "ask-stale",
        &[
            "qa",
            "ask",
            "Is the stale projection current?",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(stale.exit_code, 6, "stdout: {}", stale.stdout);
    assert_eq!(error_of(&stale)["code"], "STALE_PROJECTION");

    let down = run_json(
        &fixture,
        "ask-down",
        &[
            "qa",
            "ask",
            "Is the semantic core unavailable right now?",
            "--project",
            HANDLE_A,
        ],
        None,
    );
    assert_eq!(down.exit_code, 8, "stdout: {}", down.stdout);
    assert_eq!(error_of(&down)["code"], "SEMANTIC_CONTRACT_UNAVAILABLE");

    // Text mode renders the grounded answer with its citation line.
    let text = run_parts(
        &fixture,
        &[
            "qa",
            "ask",
            "What are the current requirements?",
            "--project",
            HANDLE_A,
        ],
    );
    assert_eq!(text.exit_code, 0, "stdout: {}", text.stdout);
    assert!(text.stdout.contains("state: answered"), "{}", text.stdout);
    assert!(text.stdout.contains("cite-a-1"), "{}", text.stdout);
    assert!(text.stdout.contains("Dùng MFA"), "{}", text.stdout);
}

#[test]
fn graph_and_answer_reads_are_deterministic_on_replay() {
    let fixture = ready_fixture("graph-replay", false, RUNTIME_ID, false);

    let first = run_json(
        &fixture,
        "replay-list-1",
        &["graph", "list", "--project", HANDLE_A],
        None,
    );
    let second = run_json(
        &fixture,
        "replay-list-2",
        &["graph", "list", "--project", HANDLE_A],
        None,
    );
    assert_eq!(first.exit_code, 0, "stdout: {}", first.stdout);
    assert_eq!(second.exit_code, 0, "stdout: {}", second.stdout);
    assert_eq!(result_of(&first), result_of(&second));

    let ask = |label: &str| {
        run_json(
            &fixture,
            label,
            &[
                "qa",
                "ask",
                "What are the current requirements?",
                "--project",
                HANDLE_A,
            ],
            None,
        )
    };
    let first_answer = ask("replay-ask-1");
    let second_answer = ask("replay-ask-2");
    assert_eq!(first_answer.exit_code, 0, "stdout: {}", first_answer.stdout);
    assert_eq!(
        second_answer.exit_code, 0,
        "stdout: {}",
        second_answer.stdout
    );
    assert_eq!(result_of(&first_answer), result_of(&second_answer));
}
