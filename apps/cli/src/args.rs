//! Command-line parsing shared by every command.
//!
//! Global options (`--format`, `--json`, `--input`) are accepted before or
//! after the command words, and valued options accept both `--flag value`
//! and `--flag=value`. Anything unknown is a usage error; parsing never
//! guesses a meaning for a token it does not own.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::PathBuf;

use crate::envelope::{CliError, EXIT_USAGE};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    #[default]
    Text,
    Json,
}

/// Where a `--input` body is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSource {
    Stdin,
    File(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EarlyExit {
    Version,
    Help,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedArgs {
    pub format: Format,
    pub input: Option<InputSource>,
    /// The validated `--input` JSON body, kept for commands that bind one.
    pub input_body: Option<serde_json::Value>,
    pub positionals: Vec<String>,
    pub options: HashMap<String, OsString>,
    pub early: Option<EarlyExit>,
}

const VALUED_FLAGS: &[&str] = &[
    "format",
    "input",
    "project",
    "catalog-revision",
    "runtime-id",
    "limit",
    "idempotency-key",
    "revision",
    "if-match",
    "expected-revision",
    "reason",
    "status",
    "node-limit",
    "nodeLimit",
    "edge-limit",
    "edgeLimit",
    "depth",
    "projection-revision",
    "projectionRevision",
    "question",
    "offset",
    "connector-type",
    "connectorType",
    "fixture-reference",
    "fixtureReference",
    "teams-setup-handle",
    "teamsSetupHandle",
    "github-setup-handle",
    "githubSetupHandle",
    "capability",
    "capabilities",
    "run-revision",
    "expected-run-revision",
    "output",
];

pub const HELP_TEXT: &str = "\
projecta — Projecta local command-line client

Usage:
  projecta --version
  projecta --help
  projecta runtime status [options]
  projecta runtime start [options]
  projecta runtime stop [--runtime-id <id>] [options]
  projecta project list [--limit <1-100>] [options]
  projecta project show --project <handle> [--catalog-revision <rev>] [options]
  projecta project overview --project <handle> [--catalog-revision <rev>] [options]
  projecta note list --project <handle> [--limit <1-100>] [options]
  projecta note show <note> --project <handle> [options]
  projecta note draft create --project <handle> --input <path|-> [options]
  projecta note draft show <draft> --project <handle> [options]
  projecta note draft update <draft> --project <handle> --input <path|-> [options]
  projecta note draft commit <draft> --project <handle> [options]
  projecta note capture --project <handle> --input <path|-> [options]
  projecta note assist --project <handle> --input <path|-> [options]
  projecta review list --project <handle> [--status <pending-review|validated|all>] [--limit <1-100>] [options]
  projecta review show <candidate> --project <handle> [options]
  projecta review validate <candidate> --project <handle> [options]
  projecta review approve <candidate> --project <handle> [--idempotency-key <k>] [--input <path|->] [options]
  projecta review reject <candidate> --project <handle> --reason <text> [--idempotency-key <k>] [--input <path|->] [options]
  projecta review abstain <candidate> --project <handle> [--idempotency-key <k>] [--input <path|->] [options]
  projecta graph list --project <handle> [--node-limit <1-100>] [--edge-limit <1-200>] [--projection-revision <r>] [options]
  projecta graph show [<node>] --project <handle> [options]
  projecta graph neighbors <node> --project <handle> [--edge-limit <1-100>] [--depth 1] [options]
  projecta graph evidence <node> --project <handle> [options]
  projecta graph lifecycle <node> --project <handle> [options]
  projecta qa ask [--question <text> | <question text>] --project <handle> [--limit <1-100>] [--input <path|->] [options]
  projecta connector catalog [options]
  projecta connector list --project <handle> [--limit <1-100>] [--offset <0-10000>] [options]
  projecta connector show <installation> --project <handle> [options]
  projecta connector create --project <handle> --input <path|-> [options]
  projecta connector update <installation> --project <handle> [--input <path|->] [--expected-revision <n>] [options]
  projecta connector enable <installation> --project <handle> [--expected-revision <n>] [options]
  projecta connector disable <installation> --project <handle> [--expected-revision <n>] [options]
  projecta connector delete <installation> --project <handle> [options]
  projecta connector sync <installation> --project <handle> [--expected-revision <n>] [--idempotency-key <k>] [options]
  projecta connector run list <installation> --project <handle> [--limit <1-100>] [options]
  projecta connector run show <installation> <run> --project <handle> [options]
  projecta connector run retry <installation> <run> --project <handle> [--expected-revision <n>] [--run-revision <n>] [options]
  projecta project export --project <handle> --output <zip> --confirm [options]
  projecta project import preview --input <zip|-> [options]
  projecta project import apply <token> --confirm [options]
  projecta project import status <token> [options]
  projecta project import cancel <token> [options]
  projecta connector run <installation> --project <handle> [options]  (alias for connector sync)

Options:
  --format <json|text>   Output format (default: text). --json is a shortcut for --format json.
  --input <path|->       Read a JSON input body from a file, or from stdin when '-'.
  --project <handle>     Opaque project handle from 'project list' (scoped commands).
  --catalog-revision <r> Catalog revision the handle was read from; resolved from the
                         current catalog when omitted.
  --runtime-id <id>      Stop only the runtime with this exact runtime ID.
  --limit <1-100>        Maximum projects returned by 'project list' (default 100).
  --idempotency-key <k>  Idempotency key for a create/capture/commit write; otherwise
                         taken from the input DTO or generated for this invocation.
  --revision <n>         Draft revision a command must match (aliases: --if-match,
  --if-match <n>         --expected-revision). Draft update requires one; when omitted
  --expected-revision <n> it is read from the current draft first.
  --reason <text>        Rejection reason for 'review reject' (or a reason field in --input).
  --status <s>           Candidate status filter for 'review list' (default: pending-review).
  --node-limit <n>       Maximum nodes in a graph page (1-100, default 50; alias --limit).
  --edge-limit <n>       Maximum edges in a graph page (1-200 for 'graph list', 1-100 for neighbors).
  --depth <n>            Traversal depth for 'graph neighbors'; only the single finite hop (1) exists.
  --projection-revision <r> Pin a graph read to one projection revision; a stale pin is refused (exit 6).
  --question <text>      Question for 'qa ask' (or positional text, or a 'question' field in --input).
  --offset <n>           Offset for 'connector list' (0-10000, default 0).
  --connector-type <t>   Connector type for create: json-mock (default), teams, or github-public-issues.
  --fixture-reference <r> Server-approved fixture reference for a json-mock installation.
  --teams-setup-handle <h> Operator setup handle for a teams installation (a reference, never a secret).
  --github-setup-handle <h> Operator setup handle for a github-public-issues installation.
  --capability <c>       Capability for create/update (comma-separated allowed; default inbound-import).
  --run-revision <n>     Run revision a retry must match (alias --expected-run-revision); read from the run when omitted.
  --output <zip>         Destination file for 'project export' (must not already exist).
  --confirm              Explicit confirmation for 'project export' and 'project import apply';
                         no interactive prompt ever substitutes for it.
  --version              Print the client version.
  --help, -h             Print this help.

Exit codes:
  0  success
  2  usage or input error
  3  runtime stopped, not ready, or interrupted
  4  runtime lock, port, ownership, or identity conflict
  5  access or unsafe scope refusal
  6  stale revision or idempotency conflict
  7  domain validation, not found, or unsupported
  8  unexpected I/O, API, or runtime failure

Business commands attach to the one shared per-user local runtime. They never
start it implicitly: run 'projecta runtime start' first. There is no --url or
port override; the runtime is discovered by its published identity.
";

fn token_text(token: &OsString) -> Option<String> {
    token.to_str().map(str::to_string)
}

/// Decide the output format before full parsing so that even usage failures
/// can honor an explicitly requested JSON mode. An invalid `--format` value
/// leaves the mode at the text default.
fn sniff_format(tokens: &[OsString]) -> Format {
    let mut index = 0;
    while index < tokens.len() {
        let Some(text) = token_text(&tokens[index]) else {
            index += 1;
            continue;
        };
        if text == "--json" {
            return Format::Json;
        }
        if text == "--format" {
            if let Some(value) = tokens.get(index + 1).and_then(token_text) {
                if value == "json" {
                    return Format::Json;
                }
                if value == "text" {
                    return Format::Text;
                }
            }
        }
        if let Some(value) = text.strip_prefix("--format=") {
            if value == "json" {
                return Format::Json;
            }
            if value == "text" {
                return Format::Text;
            }
        }
        index += 1;
    }
    Format::Text
}

fn usage(message: impl Into<String>) -> CliError {
    CliError::new(EXIT_USAGE, "USAGE_ERROR", message)
}

/// Parse raw argv (without the program name). On error the returned
/// `CliError` plus the sniffed format let the caller render in the mode the
/// caller asked for whenever that mode itself was valid.
pub fn parse(tokens: &[OsString]) -> Result<ParsedArgs, (Format, CliError)> {
    let format = sniff_format(tokens);
    let fail = |error: CliError| Err((format, error));
    let mut parsed = ParsedArgs {
        format,
        ..ParsedArgs::default()
    };
    let mut seen_flags: HashSet<String> = HashSet::new();
    let mut index = 0;
    let mut only_positional = false;

    while index < tokens.len() {
        let token = &tokens[index];
        let Some(text) = token_text(token) else {
            // A non-Unicode token cannot be a flag or a command word; keep it
            // as a positional only where a path value is expected, which the
            // valued-flag branch below handles before reaching this point.
            return fail(usage(
                "Arguments must be valid Unicode text (paths may be passed to --input).",
            ));
        };
        if only_positional {
            parsed.positionals.push(text);
            index += 1;
            continue;
        }
        match text.as_str() {
            "--" => {
                only_positional = true;
                index += 1;
                continue;
            }
            "--help" | "-h" | "help" => {
                parsed.early = Some(EarlyExit::Help);
                index += 1;
                continue;
            }
            "--version" | "-V" | "version" => {
                parsed.early = Some(EarlyExit::Version);
                index += 1;
                continue;
            }
            "--json" => {
                if !seen_flags.insert("json".to_string()) {
                    return fail(usage("Option --json was given more than once."));
                }
                parsed.format = Format::Json;
                index += 1;
                continue;
            }
            "--confirm" => {
                if !seen_flags.insert("confirm".to_string()) {
                    return fail(usage("Option --confirm was given more than once."));
                }
                parsed
                    .options
                    .insert("confirm".to_string(), OsString::from("true"));
                index += 1;
                continue;
            }
            _ => {}
        }
        if let Some(long) = text.strip_prefix("--") {
            let (name, inline_value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (long, None),
            };
            if name == "confirm" {
                let value = inline_value.as_deref().unwrap_or("true");
                if !matches!(value, "true" | "false") {
                    return fail(usage("Option --confirm accepts no value or =true/=false."));
                }
                if !seen_flags.insert("confirm".to_string()) {
                    return fail(usage("Option --confirm was given more than once."));
                }
                parsed
                    .options
                    .insert("confirm".to_string(), OsString::from(value));
                index += 1;
                continue;
            }
            if !VALUED_FLAGS.contains(&name) {
                return fail(usage(format!("Unknown option --{name}.")));
            }
            if !seen_flags.insert(name.to_string()) {
                return fail(usage(format!("Option --{name} was given more than once.")));
            }
            let value: OsString = if let Some(value) = inline_value {
                if value.is_empty() {
                    return fail(usage(format!("Option --{name} requires a value.")));
                }
                OsString::from(value)
            } else {
                let Some(next) = tokens.get(index + 1) else {
                    return fail(usage(format!("Option --{name} requires a value.")));
                };
                // A following option-like token is never swallowed as a value,
                // except the lone '-' of --input, which means stdin.
                let next_is_option =
                    token_text(next).is_some_and(|text| text.starts_with('-') && text != "-");
                if next_is_option {
                    return fail(usage(format!("Option --{name} requires a value.")));
                }
                index += 1;
                next.clone()
            };
            match name {
                "format" => {
                    let Some(value) = value.to_str() else {
                        return fail(usage("Option --format requires 'json' or 'text'."));
                    };
                    parsed.format = match value {
                        "json" => Format::Json,
                        "text" => Format::Text,
                        _ => {
                            return fail(usage("Option --format requires 'json' or 'text'."));
                        }
                    };
                }
                "input" => {
                    parsed.input = Some(if value == "-" {
                        InputSource::Stdin
                    } else {
                        InputSource::File(PathBuf::from(value))
                    });
                }
                _ => {
                    parsed.options.insert(name.to_string(), value);
                }
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            return fail(usage(format!("Unknown option {text}.")));
        }
        parsed.positionals.push(text);
        index += 1;
    }
    Ok(parsed)
}

impl ParsedArgs {
    #[must_use]
    pub fn option(&self, name: &str) -> Option<String> {
        self.options
            .get(name)
            .and_then(|value| value.to_str())
            .map(str::to_string)
    }

    /// Reject options this command does not own.
    pub fn reject_foreign_options(&self, allowed: &[&str], command: &str) -> Result<(), CliError> {
        for name in self.options.keys() {
            if !allowed.contains(&name.as_str()) {
                return Err(usage(format!(
                    "Option --{name} is not valid for '{command}'."
                )));
            }
        }
        Ok(())
    }
}

/// The command words, joined for envelopes and messages. A trailing
/// positional argument (a note or draft handle) is not part of the label.
#[must_use]
pub fn command_label(positionals: &[String]) -> String {
    match positionals {
        [group, second, third, ..]
            if matches!(group.as_str(), "note" | "notes")
                && matches!(second.as_str(), "draft" | "drafts") =>
        {
            format!("{group} {second} {third}")
        }
        [group, second, third, ..] if group == "project" && second == "import" => {
            format!("{group} {second} {third}")
        }
        [group, action, ..] => format!("{group} {action}"),
        [group] => group.clone(),
        _ => "projecta".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, EarlyExit, Format, InputSource};
    use std::ffi::OsString;

    fn tokens(parts: &[&str]) -> Vec<OsString> {
        parts.iter().map(OsString::from).collect()
    }

    #[test]
    fn format_may_follow_the_command_words() {
        let parsed = parse(&tokens(&["project", "list", "--format", "json"])).expect("parses");
        assert_eq!(parsed.format, Format::Json);
        assert_eq!(parsed.positionals, ["project", "list"]);
    }

    #[test]
    fn equals_form_and_shortcuts_are_accepted() {
        let parsed = parse(&tokens(&["--format=json", "runtime", "status"])).expect("parses");
        assert_eq!(parsed.format, Format::Json);
        let parsed = parse(&tokens(&["runtime", "status", "--json"])).expect("parses");
        assert_eq!(parsed.format, Format::Json);
    }

    #[test]
    fn input_dash_means_stdin_and_paths_keep_unicode() {
        let parsed = parse(&tokens(&["project", "list", "--input", "-"])).expect("parses");
        assert_eq!(parsed.input, Some(InputSource::Stdin));
        let parsed = parse(&tokens(&[
            "--input",
            "dữ liệu/đầu vào.json",
            "project",
            "list",
        ]))
        .expect("parses");
        match parsed.input {
            Some(InputSource::File(path)) => {
                assert!(path.to_string_lossy().contains("dữ liệu"));
            }
            other => panic!("expected a file input, got {other:?}"),
        }
    }

    #[test]
    fn unknown_and_duplicate_options_are_usage_errors() {
        let (format, _) = parse(&tokens(&["project", "list", "--url", "http://x"]))
            .expect_err("unknown option must fail");
        assert_eq!(format, Format::Text);
        assert!(parse(&tokens(&[
            "--format", "json", "--format", "text", "project", "list"
        ]))
        .is_err());
        assert!(parse(&tokens(&["project", "list", "--project"])).is_err());
        assert!(parse(&tokens(&["--format", "yaml", "project", "list"])).is_err());
    }

    #[test]
    fn version_and_help_are_early_exits() {
        let parsed = parse(&tokens(&["--version"])).expect("parses");
        assert_eq!(parsed.early, Some(EarlyExit::Version));
        let parsed = parse(&tokens(&["runtime", "--help"])).expect("parses");
        assert_eq!(parsed.early, Some(EarlyExit::Help));
    }
}
