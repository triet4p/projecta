//! Binary-level contract tests: the compiled `projecta` executable driven
//! exactly like a PowerShell script would drive it—argv, stdin, stdout and
//! stderr separation, and `$LASTEXITCODE`-style exit codes.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Run {
    output: Output,
}

impl Run {
    fn code(&self) -> i32 {
        self.output.status.code().expect("process exit code")
    }

    fn stdout_text(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).expect("stdout is UTF-8")
    }

    fn stderr_text(&self) -> String {
        String::from_utf8(self.output.stderr.clone()).expect("stderr is UTF-8")
    }

    fn document(&self) -> serde_json::Value {
        let text = self.stdout_text();
        let trimmed = text.trim_end_matches(['\r', '\n']);
        assert!(
            !trimmed.contains('\n'),
            "stdout must be one JSON line: {text:?}"
        );
        serde_json::from_str(trimmed).expect("stdout parses as one JSON document")
    }
}

fn temp_root(label: &str) -> PathBuf {
    let unique = format!(
        "projecta-cli-binary-{}-{label}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    );
    let root = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(root.join("state")).expect("temp data root");
    root
}

fn run(args: &[&str], data_root: &PathBuf, stdin_body: Option<&[u8]>) -> Run {
    let mut command = Command::new(env!("CARGO_BIN_EXE_projecta"));
    command
        .args(args)
        .env("PROJECTA_LAUNCHER_DATA_ROOT", data_root)
        .env("PROJECTA_LAUNCHER_PACKAGE_ROOT", data_root)
        .env_remove("PROJECTA_DESKTOP_PACKAGE_ROOT")
        .stdin(if stdin_body.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("cli spawns");
    if let Some(body) = stdin_body {
        child
            .stdin
            .as_mut()
            .expect("piped stdin")
            .write_all(body)
            .expect("stdin body");
    }
    Run {
        output: child.wait_with_output().expect("cli output"),
    }
}

#[test]
fn version_text_and_json_are_clean_stdout() {
    let root = temp_root("version");
    let text = run(&["--version"], &root, None);
    assert_eq!(text.code(), 0);
    assert_eq!(text.stdout_text(), "projecta 1.0.1\n");
    assert!(
        !text.output.stdout.starts_with(&[0xEF, 0xBB, 0xBF]),
        "no BOM"
    );
    assert!(text.stderr_text().is_empty());

    let json = run(&["--format", "json", "--version"], &root, None);
    assert_eq!(json.code(), 0);
    let document = json.document();
    assert_eq!(document["ok"], true);
    assert_eq!(document["result"]["version"], "1.0.1");
    assert!(json.stderr_text().is_empty());
}

#[test]
fn stopped_runtime_status_and_business_refusal() {
    let root = temp_root("stopped");

    let status = run(&["runtime", "status", "--json"], &root, None);
    assert_eq!(status.code(), 0);
    let document = status.document();
    assert_eq!(document["result"]["state"], "stopped");
    assert_eq!(document["result"]["code"], "RUNTIME_STOPPED");
    assert!(status.stderr_text().is_empty());

    let list = run(&["project", "list", "--format", "json"], &root, None);
    assert_eq!(list.code(), 3);
    let document = list.document();
    assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
    assert!(list.stderr_text().is_empty());

    let text = run(&["project", "list"], &root, None);
    assert_eq!(text.code(), 3);
    assert!(
        text.stdout_text().is_empty(),
        "text failures stay off stdout"
    );
    assert!(text.stderr_text().contains("RUNTIME_STOPPED"));
}

#[test]
fn usage_errors_honor_an_explicit_json_mode() {
    let root = temp_root("usage");
    let run_result = run(
        &["project", "list", "--format", "json", "--bogus"],
        &root,
        None,
    );
    assert_eq!(run_result.code(), 2);
    let document = run_result.document();
    assert_eq!(document["error"]["code"], "USAGE_ERROR");
    assert!(run_result.stderr_text().is_empty());

    let no_command = run(&[], &root, None);
    assert_eq!(no_command.code(), 2);
    assert!(no_command.stdout_text().is_empty());
    assert!(no_command.stderr_text().contains("USAGE_ERROR"));
}

#[test]
fn stdin_input_is_validated_before_dispatch() {
    let root = temp_root("stdin");

    let valid = run(
        &["runtime", "status", "--input", "-", "--json"],
        &root,
        Some("{\"ghi chú\": \"đầu vào tiếng Việt\"}".as_bytes()),
    );
    assert_eq!(valid.code(), 0, "stderr: {}", valid.stderr_text());
    assert_eq!(valid.document()["result"]["state"], "stopped");

    let bom = run(
        &["runtime", "status", "--input", "-", "--json"],
        &root,
        Some(b"\xEF\xBB\xBF{\"ok\": true}"),
    );
    assert_eq!(bom.code(), 0, "a PowerShell BOM is tolerated");

    let invalid = run(
        &["runtime", "status", "--input", "-", "--json"],
        &root,
        Some(b"not json"),
    );
    assert_eq!(invalid.code(), 2);
    assert_eq!(invalid.document()["error"]["code"], "INPUT_INVALID");
    assert!(invalid.stderr_text().is_empty());
}

#[test]
fn unicode_input_path_is_read() {
    let root = temp_root("unicode");
    let input = root.join("dữ liệu").join("đầu vào.json");
    std::fs::create_dir_all(input.parent().expect("input dir")).expect("input dir");
    std::fs::write(&input, "{}").expect("input file");
    let arg = input.to_string_lossy().into_owned();
    let result = run(
        &["runtime", "status", "--input", &arg, "--json"],
        &root,
        None,
    );
    assert_eq!(result.code(), 0, "stderr: {}", result.stderr_text());
    assert_eq!(result.document()["result"]["state"], "stopped");
}

#[test]
fn help_lists_the_core_commands() {
    let root = temp_root("help");
    let help = run(&["--help"], &root, None);
    assert_eq!(help.code(), 0);
    let text = help.stdout_text();
    for needle in [
        "runtime status",
        "runtime start",
        "runtime stop",
        "project list",
        "project show",
        "project overview",
        "note list",
        "note show",
        "note draft create",
        "note draft update",
        "note draft commit",
        "note capture",
        "note assist",
        "review list",
        "review show",
        "review validate",
        "review approve",
        "review reject",
        "review abstain",
        "graph list",
        "graph show",
        "graph neighbors",
        "graph evidence",
        "graph lifecycle",
        "qa ask",
        "connector catalog",
        "connector list",
        "connector show",
        "connector create",
        "connector update",
        "connector enable",
        "connector disable",
        "connector sync",
        "connector run list",
        "connector run show",
        "connector run retry",
        "project export",
        "project import preview",
        "project import apply",
        "project import status",
        "project import cancel",
        "--output",
        "--confirm",
        "--reason",
        "--format",
    ] {
        assert!(text.contains(needle), "help must mention {needle}");
    }
    assert!(help.stderr_text().is_empty());
}

#[test]
fn stopped_runtime_refuses_note_commands_with_exit_3() {
    let root = temp_root("notes-stopped");
    let run = run(
        &[
            "note",
            "list",
            "--project",
            "handle-project-a-0001",
            "--json",
        ],
        &root,
        None,
    );
    assert_eq!(run.code(), 3);
    let document: serde_json::Value =
        serde_json::from_str(run.stdout_text().trim()).expect("one JSON document");
    assert_eq!(document["ok"], false);
    assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
    assert!(run.stderr_text().is_empty());
}

#[test]
fn stopped_runtime_refuses_review_commands_with_exit_3() {
    let root = temp_root("review-stopped");
    let run = run(
        &[
            "review",
            "approve",
            "candidate-h-0001",
            "--project",
            "handle-project-a-0001",
            "--json",
        ],
        &root,
        None,
    );
    assert_eq!(run.code(), 3);
    let document: serde_json::Value =
        serde_json::from_str(run.stdout_text().trim()).expect("one JSON document");
    assert_eq!(document["ok"], false);
    assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
    assert_eq!(document["command"], "review approve");
    assert!(run.stderr_text().is_empty());
}

#[test]
fn stopped_runtime_refuses_graph_and_qa_commands_with_exit_3() {
    let root = temp_root("graph-stopped");
    for args in [
        &[
            "graph",
            "list",
            "--project",
            "handle-project-a-0001",
            "--json",
        ][..],
        &[
            "qa",
            "ask",
            "What are the current requirements?",
            "--project",
            "handle-project-a-0001",
            "--json",
        ],
    ] {
        let run = run(args, &root, None);
        assert_eq!(run.code(), 3, "args: {args:?}");
        let document: serde_json::Value =
            serde_json::from_str(run.stdout_text().trim()).expect("one JSON document");
        assert_eq!(document["ok"], false);
        assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
        assert!(run.stderr_text().is_empty());
    }
}

#[test]
fn stopped_runtime_refuses_connector_commands_with_exit_3() {
    let root = temp_root("connector-stopped");
    for args in [
        &["connector", "catalog", "--json"][..],
        &[
            "connector",
            "list",
            "--project",
            "handle-project-a-0001",
            "--json",
        ][..],
        &[
            "connector",
            "sync",
            "ci-seed-alpha",
            "--project",
            "handle-project-a-0001",
            "--json",
        ][..],
        &[
            "connector",
            "delete",
            "ci-seed-alpha",
            "--project",
            "handle-project-a-0001",
            "--json",
        ][..],
    ] {
        let run = run(args, &root, None);
        assert_eq!(run.code(), 3, "args: {args:?}");
        let document: serde_json::Value =
            serde_json::from_str(run.stdout_text().trim()).expect("one JSON document");
        assert_eq!(document["ok"], false);
        assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
        assert!(run.stderr_text().is_empty());
    }
}

#[test]
fn stopped_runtime_refuses_transfer_commands_with_exit_3() {
    let root = temp_root("transfer-stopped");
    let archive = root.join("seed.projecta");
    std::fs::write(&archive, b"PK fake archive").expect("seed archive");
    let output = root.join("exported.projecta");
    let handle = "handle-project-a-0001";
    let token = "import-token-0001";
    for args in [
        &[
            "project",
            "export",
            "--project",
            handle,
            "--output",
            output.to_str().expect("utf8 path"),
            "--confirm",
            "--json",
        ][..],
        &[
            "project",
            "import",
            "preview",
            "--input",
            archive.to_str().expect("utf8 path"),
            "--json",
        ][..],
        &["project", "import", "apply", token, "--confirm", "--json"][..],
        &["project", "import", "status", token, "--json"][..],
        &["project", "import", "cancel", token, "--json"][..],
    ] {
        let run = run(args, &root, None);
        assert_eq!(run.code(), 3, "args: {args:?}");
        let document: serde_json::Value =
            serde_json::from_str(run.stdout_text().trim()).expect("one JSON document");
        assert_eq!(document["ok"], false);
        assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
        assert!(run.stderr_text().is_empty());
    }
    assert!(!output.exists(), "stopped export writes nothing");
}
