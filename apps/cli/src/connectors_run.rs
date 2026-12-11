//! Connector run actions: sync and retry with terminal-state polling,
//! plus run list and read-back. See the connector module docs for the
//! no-success-before-completion rule these actions enforce.

use std::time::Duration;

use serde_json::{json, Value};

use crate::args::ParsedArgs;
use crate::commands::{api_request, CommandContext};
use crate::connectors_render::{render_run, render_run_list};
use crate::connectors_support::*;
use crate::envelope::{CliError, Outcome, EXIT_DOMAIN, EXIT_UNEXPECTED};
use crate::notes::{
    api_get_scoped, check_handle, extract_dto, idempotency_key, scoped, scoped_headers,
};

const SYNC_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "idempotency-key",
    "revision",
    "if-match",
    "expected-revision",
];
const RETRY_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "idempotency-key",
    "revision",
    "if-match",
    "expected-revision",
    "run-revision",
    "expected-run-revision",
];
const RUN_LIST_OPTIONS: &[&str] = &["project", "catalog-revision", "limit"];
const TERMINAL_STATES: &[&str] = &[
    "succeeded",
    "empty",
    "replayed",
    "failed",
    "cancelled",
    "truncated",
    "unavailable",
];

fn run_state(body: &Value) -> Option<String> {
    body.get("state")
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// Poll a run that has not settled yet. The accepted response is never
/// relayed as completion: only a terminal state leaves this loop, and
/// exhausting the bounded poll budget is an explicit refusal.
fn await_terminal(
    context: &CommandContext,
    handle: &str,
    revision: &str,
    installation: &str,
    first: crate::commands::ApiSuccess,
) -> Result<crate::commands::ApiSuccess, CliError> {
    let mut current = first;
    for attempt in 0..=100 {
        match run_state(&current.body).as_deref() {
            Some(state) if TERMINAL_STATES.contains(&state) => return Ok(current),
            Some("running" | "in_progress") => {}
            Some(_) => return Ok(current),
            None => {
                return Err(CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The run response carried no state.",
                ));
            }
        }
        if attempt == 100 {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
        let run_handle = current_run_handle(&current.body);
        current = api_get_scoped(
            context,
            &run_path(handle, installation, &run_handle),
            handle,
            revision,
        )?;
    }
    Err(run_not_terminal(&current, installation))
}

const SCOPED_OPTIONS: &[&str] = &["project", "catalog-revision"];

fn current_run_handle(body: &Value) -> String {
    body.get("handle")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn run_not_terminal(success: &crate::commands::ApiSuccess, installation: &str) -> CliError {
    CliError::new(
        EXIT_UNEXPECTED,
        "CONNECTOR_RUN_NOT_TERMINAL",
        format!(
            "Connector run for {installation} had not reached a terminal state; it is not reported as complete. Read it back with 'connector run show'."
        ),
    )
    .with_correlation(success.request_id.clone(), success.operation_id.clone(), None)
}

/// A started run known to be terminal: success states are exit 0,
/// failure states refuse explicitly with the safe failure code named.
fn terminal_outcome(
    success: crate::commands::ApiSuccess,
    handle: &str,
    revision: &str,
) -> Result<Outcome, CliError> {
    let state = run_state(&success.body).unwrap_or_default();
    let body = cited(&success.body, handle, revision);
    match state.as_str() {
        "succeeded" | "empty" | "replayed" | "truncated" => {
            let text = render_run(&body);
            Ok(outcome_of(success, body, text))
        }
        other => {
            let failure = body
                .get("failureCode")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("-");
            let run_handle = current_run_handle(&body);
            Err(CliError::new(
                EXIT_DOMAIN,
                "CONNECTOR_RUN_FAILED",
                format!(
                    "Connector run {run_handle} ended in state '{other}' (failureCode: {failure}); the sync did not succeed."
                ),
            )
            .with_correlation(success.request_id, success.operation_id, Some(success.status)))
        }
    }
}

pub(crate) fn connector_sync(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SYNC_OPTIONS, "connector sync")?;
    check_handle(installation, "installation")?;
    let dto = extract_dto(parsed, false, "connector sync")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
        reject_unknown_fields(
            &dto.body,
            &["expectedInstallationRevision"],
            "connector sync",
        )?;
    }
    let key = idempotency_key(parsed, dto.as_ref())?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    // Read the installation first: it resolves a missing expected
    // revision and refuses a disabled installation before anything runs.
    let current = fetch_installation(context, &handle, &revision, installation)?;
    if !enabled_of(&current.body)? {
        return Err(disabled_error(installation).with_correlation(current.request_id, None, None));
    }
    let expected = match installation_revision(parsed, dto.as_ref())? {
        Some(value) if value >= 1 => value,
        Some(_) => {
            return Err(CliError::usage(
                "Expected installation revision must be a positive integer.",
            ));
        }
        None => body_revision(&current.body, "revision").ok_or_else(|| {
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                "The installation response carried no revision.",
            )
        })?,
    };
    let mut headers: Vec<(&str, &str)> = scoped_headers(&handle, &revision).to_vec();
    headers.push(("Idempotency-Key", key.as_str()));
    let started = api_request(
        context,
        "POST",
        &runs_path(&handle, installation),
        &headers,
        Some(&json!({ "expectedInstallationRevision": expected })),
    )?;
    let terminal = await_terminal(context, &handle, &revision, installation, started)?;
    terminal_outcome(terminal, &handle, &revision)
}

pub(crate) fn run_list(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(RUN_LIST_OPTIONS, "connector run list")?;
    check_handle(installation, "installation")?;
    let limit = crate::commands::parse_limit(parsed)?;
    let dto = extract_dto(parsed, false, "connector run list")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!("{}?limit={limit}", runs_path(&handle, installation));
    let success = api_get_scoped(context, &path, &handle, &revision)?;
    let body = cited(&success.body, &handle, &revision);
    let text = render_run_list(&body);
    Ok(outcome_of(success, body, text))
}

pub(crate) fn run_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
    run: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "connector run show")?;
    check_handle(installation, "installation")?;
    check_handle(run, "run")?;
    let dto = extract_dto(parsed, false, "connector run show")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let success = api_get_scoped(
        context,
        &run_path(&handle, installation, run),
        &handle,
        &revision,
    )?;
    let body = cited(&success.body, &handle, &revision);
    let text = render_run(&body);
    Ok(outcome_of(success, body, text))
}

pub(crate) fn run_retry(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
    run: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(RETRY_OPTIONS, "connector run retry")?;
    check_handle(installation, "installation")?;
    check_handle(run, "run")?;
    let dto = extract_dto(parsed, false, "connector run retry")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
        reject_unknown_fields(
            &dto.body,
            &["expectedInstallationRevision", "expectedRunRevision"],
            "connector run retry",
        )?;
    }
    // The retry route mints its own server-side key; a supplied key is
    // validated for shape but not presented as honoured by the server.
    let _ = idempotency_key(parsed, dto.as_ref())?;
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let current = fetch_installation(context, &handle, &revision, installation)?;
    if !enabled_of(&current.body)? {
        return Err(disabled_error(installation).with_correlation(current.request_id, None, None));
    }
    let expected_installation = match installation_revision(parsed, dto.as_ref())? {
        Some(value) if value >= 1 => value,
        Some(_) => {
            return Err(CliError::usage(
                "Expected installation revision must be a positive integer.",
            ));
        }
        None => body_revision(&current.body, "revision").ok_or_else(|| {
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                "The installation response carried no revision.",
            )
        })?,
    };
    let object = dto.as_ref().map(dto_object).transpose()?;
    let expected_run = match run_revision(parsed, object)? {
        Some(value) => value,
        None => {
            let parent = api_get_scoped(
                context,
                &run_path(&handle, installation, run),
                &handle,
                &revision,
            )?;
            body_revision(&parent.body, "revision").ok_or_else(|| {
                CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The run response carried no revision.",
                )
            })?
        }
    };
    if expected_run == 0 {
        return Err(CliError::usage(
            "Expected run revision must be a positive integer.",
        ));
    }
    let started = api_request(
        context,
        "POST",
        &format!("{}/retry", run_path(&handle, installation, run)),
        &scoped_headers(&handle, &revision),
        Some(&json!({
            "expectedInstallationRevision": expected_installation,
            "expectedRunRevision": expected_run,
        })),
    )?;
    let terminal = await_terminal(context, &handle, &revision, installation, started)?;
    terminal_outcome(terminal, &handle, &revision)
}
