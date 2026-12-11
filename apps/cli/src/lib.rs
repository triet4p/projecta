//! Projecta local command-line client.
//!
//! One console entry point over the same per-user local runtime the Desktop
//! uses: explicit runtime lifecycle, project discovery bound per request,
//! a single JSON document on stdout in machine mode, and the documented
//! exit-code taxonomy for scripts.

mod args;
mod commands;
mod connectors;
mod connectors_render;
mod connectors_run;
mod connectors_support;
mod envelope;
mod graph;
mod graph_render;
mod http;
mod notes;
mod platform;
mod review;
mod roots;
mod runtime;
mod sha256;
mod supervisor;
mod transfer;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::time::Duration;

use args::{EarlyExit, Format, InputSource};
use commands::CommandContext;
use envelope::{CliError, EXIT_OK, EXIT_USAGE};

/// Everything the real process reads from its environment, bundled so tests
/// can point the same code at fixture roots and a fake API port.
#[derive(Debug)]
pub struct Config {
    pub roots: roots::Roots,
    pub api_port: u16,
    pub start_deadline: Duration,
    pub stop_deadline: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            roots: roots::resolve(),
            api_port: runtime::DEFAULT_API_PORT,
            start_deadline: Duration::from_secs(180),
            stop_deadline: Duration::from_secs(120),
        }
    }
}

/// Captured result of one execution, before anything touches the streams.
#[derive(Debug, Clone)]
pub struct ExecResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Run the CLI with the process environment and stream output. Returns the
/// process exit code.
#[must_use]
pub fn run() -> i32 {
    let tokens: Vec<OsString> = std::env::args_os().skip(1).collect();
    run_with_tokens(&tokens, &Config::default())
}

pub(crate) fn run_with_tokens(tokens: &[OsString], config: &Config) -> i32 {
    let result = execute(tokens, config);
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    let _ = handle.write_all(result.stdout.as_bytes());
    let _ = handle.flush();
    if !result.stderr.is_empty() {
        let stderr = std::io::stderr();
        let mut handle = stderr.lock();
        let _ = handle.write_all(result.stderr.as_bytes());
        let _ = handle.flush();
    }
    result.exit_code
}

/// Pure execution core: parse, validate input, dispatch, render. Tests drive
/// this directly and assert on the captured streams.
pub(crate) fn execute(tokens: &[OsString], config: &Config) -> ExecResult {
    let mut parsed = match args::parse(tokens) {
        Ok(parsed) => parsed,
        Err((format, error)) => return render_error(format, "projecta", &error),
    };

    if let Some(early) = &parsed.early {
        return render_early(&parsed, early);
    }

    let label = args::command_label(&parsed.positionals);

    if let Err(error) = validate_command_shape(&parsed) {
        return render_error(parsed.format, &label, &error);
    }

    // The import preview input is a binary archive, not a JSON DTO: leave
    // it unread here and let the transfer command stream it from its
    // source (file or stdin) itself.
    let binary_preview_input = matches!(
        parsed.positionals.as_slice(),
        [group, action, third, ..] if group == "project" && action == "import" && third == "preview"
    );
    if !binary_preview_input {
        if let Some(input) = &parsed.input.clone() {
            match read_input(input) {
                Ok(body) => parsed.input_body = Some(body),
                Err(error) => return render_error(parsed.format, &label, &error),
            }
        }
    }

    let context = CommandContext {
        roots: config.roots.clone(),
        api_port: config.api_port,
        start_deadline: config.start_deadline,
        stop_deadline: config.stop_deadline,
    };
    match commands::dispatch(&parsed, &context) {
        Ok(outcome) => match parsed.format {
            Format::Json => ExecResult {
                exit_code: EXIT_OK,
                stdout: format!("{}\n", envelope::success_document(&label, &outcome)),
                stderr: String::new(),
            },
            Format::Text => ExecResult {
                exit_code: EXIT_OK,
                stdout: format!("{}\n", outcome.text),
                stderr: String::new(),
            },
        },
        Err(error) => render_error(parsed.format, &label, &error),
    }
}

fn validate_command_shape(parsed: &args::ParsedArgs) -> Result<(), CliError> {
    // Unknown commands and foreign options are usage errors. The dispatch
    // table owns the precise option sets; here we only reject a missing
    // command before input is consumed.
    if parsed.positionals.is_empty() {
        return Err(CliError::usage(
            "A command is required. Run with --help for usage.",
        ));
    }
    Ok(())
}

fn render_early(parsed: &args::ParsedArgs, early: &EarlyExit) -> ExecResult {
    match early {
        EarlyExit::Version => {
            let version = env!("CARGO_PKG_VERSION");
            match parsed.format {
                Format::Json => {
                    let outcome = commands::meta_outcome(
                        commands::version_result(),
                        format!("projecta {version}"),
                    );
                    ExecResult {
                        exit_code: EXIT_OK,
                        stdout: format!("{}\n", envelope::success_document("version", &outcome)),
                        stderr: String::new(),
                    }
                }
                Format::Text => ExecResult {
                    exit_code: EXIT_OK,
                    stdout: format!("projecta {version}\n"),
                    stderr: String::new(),
                },
            }
        }
        EarlyExit::Help => match parsed.format {
            Format::Json => {
                let outcome = commands::meta_outcome(
                    serde_json::json!({"help": args::HELP_TEXT}),
                    args::HELP_TEXT,
                );
                ExecResult {
                    exit_code: EXIT_OK,
                    stdout: format!("{}\n", envelope::success_document("help", &outcome)),
                    stderr: String::new(),
                }
            }
            Format::Text => ExecResult {
                exit_code: EXIT_OK,
                stdout: args::HELP_TEXT.to_string(),
                stderr: String::new(),
            },
        },
    }
}

fn render_error(format: Format, label: &str, error: &CliError) -> ExecResult {
    match format {
        Format::Json => ExecResult {
            exit_code: error.exit,
            stdout: format!("{}\n", envelope::error_document(label, error)),
            stderr: String::new(),
        },
        Format::Text => ExecResult {
            exit_code: error.exit,
            stdout: String::new(),
            stderr: format!("projecta: {}\n", error),
        },
    }
}

/// Read a `--input` body fully and require it to be UTF-8 JSON. The parsed
/// body is kept for commands that bind one; read-only core commands still
/// validate (and consume) it. A missing file or malformed body is a
/// usage/input error, never a partial side effect.
fn read_input(source: &InputSource) -> Result<serde_json::Value, CliError> {
    let bytes = match source {
        InputSource::Stdin => {
            let mut buffer = Vec::new();
            std::io::stdin()
                .lock()
                .read_to_end(&mut buffer)
                .map_err(|error| {
                    CliError::new(
                        EXIT_USAGE,
                        "INPUT_READ_FAILED",
                        format!("Could not read input from stdin: {error}"),
                    )
                })?;
            buffer
        }
        InputSource::File(path) => std::fs::read(path).map_err(|error| {
            CliError::new(
                EXIT_USAGE,
                "INPUT_READ_FAILED",
                format!("Could not read input file '{}': {error}", path.display()),
            )
        })?,
    };
    // PowerShell may prepend a byte-order mark when piping; tolerate one.
    let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else {
        &bytes[..]
    };
    let text = std::str::from_utf8(bytes).map_err(|_| {
        CliError::new(
            EXIT_USAGE,
            "INPUT_INVALID",
            "Input is not valid UTF-8 text.",
        )
    })?;
    serde_json::from_str::<serde_json::Value>(text)
        .map_err(|_| CliError::new(EXIT_USAGE, "INPUT_INVALID", "Input is not valid JSON."))
}

#[cfg(test)]
mod tests {
    use super::{execute, Config};
    use crate::roots::Roots;
    use std::ffi::OsString;

    fn config_for(data_root: std::path::PathBuf) -> Config {
        Config {
            roots: Roots::from_parts(Some(data_root), None, None),
            api_port: 18732,
            start_deadline: std::time::Duration::from_secs(1),
            stop_deadline: std::time::Duration::from_secs(1),
        }
    }

    fn temp_data_root(label: &str) -> std::path::PathBuf {
        let unique = format!(
            "projecta-cli-test-{}-{label}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(root.join("state")).expect("temp root");
        root
    }

    fn tokens(parts: &[&str]) -> Vec<OsString> {
        parts.iter().map(OsString::from).collect()
    }

    #[test]
    fn version_and_help_obey_the_format_contract() {
        let config = config_for(temp_data_root("meta"));
        let text = execute(&tokens(&["--version"]), &config);
        assert_eq!(text.exit_code, 0);
        assert_eq!(text.stdout, "projecta 1.0.1\n");
        assert!(text.stderr.is_empty());

        let json = execute(&tokens(&["--format", "json", "--version"]), &config);
        assert_eq!(json.exit_code, 0);
        let document: serde_json::Value =
            serde_json::from_str(json.stdout.trim()).expect("one JSON document");
        assert_eq!(document["result"]["version"], "1.0.1");
        assert!(json.stderr.is_empty());

        let help = execute(&tokens(&["--help"]), &config);
        assert_eq!(help.exit_code, 0);
        assert!(help.stdout.contains("runtime status"));
    }

    #[test]
    fn no_command_is_a_usage_error_on_the_right_stream() {
        let config = config_for(temp_data_root("usage"));
        let text = execute(&tokens(&[]), &config);
        assert_eq!(text.exit_code, 2);
        assert!(text.stdout.is_empty());
        assert!(text.stderr.contains("USAGE_ERROR"));

        let json = execute(&tokens(&["--format", "json"]), &config);
        assert_eq!(json.exit_code, 2);
        let document: serde_json::Value =
            serde_json::from_str(json.stdout.trim()).expect("one JSON document");
        assert_eq!(document["error"]["code"], "USAGE_ERROR");
        assert!(json.stderr.is_empty());
    }

    #[test]
    fn stopped_runtime_blocks_business_commands_without_starting_anything() {
        let root = temp_data_root("stopped");
        let config = config_for(root.clone());
        let result = execute(&tokens(&["project", "list", "--format", "json"]), &config);
        assert_eq!(result.exit_code, 3);
        let document: serde_json::Value =
            serde_json::from_str(result.stdout.trim()).expect("one JSON document");
        assert_eq!(document["error"]["code"], "RUNTIME_STOPPED");
        assert!(document["error"]["guidance"]
            .as_str()
            .is_some_and(|text| text.contains("runtime start")));
        assert!(result.stderr.is_empty());
        // A business call must not create a runtime lock as a side effect.
        assert!(!root.join("state").join("runtime.lock").exists());
    }

    #[test]
    fn status_on_a_stopped_runtime_is_a_definitive_answer() {
        let config = config_for(temp_data_root("status"));
        let result = execute(&tokens(&["runtime", "status", "--json"]), &config);
        assert_eq!(result.exit_code, 0);
        let document: serde_json::Value =
            serde_json::from_str(result.stdout.trim()).expect("one JSON document");
        assert_eq!(document["result"]["state"], "stopped");
        assert_eq!(document["result"]["code"], "RUNTIME_STOPPED");
        assert!(result.stderr.is_empty());
    }

    #[test]
    fn malformed_stdin_input_is_usage_error_before_any_command_runs() {
        let config = config_for(temp_data_root("input"));
        // execute() reads the real stdin only when --input - is passed; here
        // a missing file exercises the same input-error path deterministically.
        let result = execute(
            &tokens(&[
                "runtime",
                "status",
                "--input",
                "no-such-input-file-xyz.json",
                "--json",
            ]),
            &config,
        );
        assert_eq!(result.exit_code, 2);
        let document: serde_json::Value =
            serde_json::from_str(result.stdout.trim()).expect("one JSON document");
        assert_eq!(document["error"]["code"], "INPUT_READ_FAILED");
    }

    #[test]
    fn valid_unicode_input_file_is_consumed() {
        let root = temp_data_root("unicode-input");
        let input = root.join("dữ liệu đầu vào.json");
        std::fs::write(&input, "{\"ghi chú\": \"nội dung tiếng Việt\"}").expect("input file");
        let config = config_for(root);
        let tokens: Vec<OsString> = vec![
            OsString::from("runtime"),
            OsString::from("status"),
            OsString::from("--input"),
            input.into_os_string(),
            OsString::from("--json"),
        ];
        let result = execute(&tokens, &config);
        assert_eq!(result.exit_code, 0, "stdout: {}", result.stdout);
    }
}
#[cfg(all(test, windows))]
mod connector_fake_api;
#[cfg(all(test, windows))]
mod connector_fake_tests;
#[cfg(all(test, windows))]
mod fake_runtime_tests;
#[cfg(all(test, windows))]
mod graph_fake_api;
#[cfg(all(test, windows))]
mod graph_fake_tests;
#[cfg(all(test, windows))]
mod note_fake_api;
#[cfg(all(test, windows))]
mod note_fake_tests;
#[cfg(all(test, windows))]
mod review_fake_api;
#[cfg(all(test, windows))]
mod review_fake_tests;
#[cfg(all(test, windows))]
mod transfer_fake_api;
#[cfg(all(test, windows))]
mod transfer_fake_tests;
