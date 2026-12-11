//! Connector commands against the shared local runtime.
//!
//! The catalog is a top-level actor read; every installation and run
//! command is bound to one project by a request-local scoped intent
//! (opaque handle plus catalog revision), exactly like the other project
//! commands, and a handle from another project is simply not found
//! there. Configuration that reaches this client carries no connector
//! secret: fixtures and operator setup handles are references the server
//! resolves, and secret-like input fields are refused before any request
//! is made. Responses are stripped of secret-like members before they
//! reach either output mode.
//!
//! A sync or retry is only reported once its run reaches a terminal
//! state. The server executes a run synchronously today, but the client
//! never trusts the accepted response alone: a run still reporting
//! `running` is polled until it settles, and a terminal failure is an
//! explicit refusal (exit 7), never a success envelope.

use serde_json::{json, Value};

use crate::args::ParsedArgs;
use crate::commands::{api_request, CommandContext};
use crate::connectors_render::{render_catalog, render_installation, render_installation_list};
use crate::connectors_run::{connector_sync, run_list, run_retry, run_show};
use crate::connectors_support::*;
use crate::envelope::{CliError, Outcome, EXIT_DOMAIN, EXIT_UNEXPECTED, EXIT_USAGE};
use crate::notes::{
    api_get_scoped, check_handle, extract_dto, idempotency_key, scoped, scoped_headers,
};

const SCOPED_OPTIONS: &[&str] = &["project", "catalog-revision"];
const LIST_OPTIONS: &[&str] = &["project", "catalog-revision", "limit", "offset"];
const CREATE_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "idempotency-key",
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
];
const UPDATE_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "revision",
    "if-match",
    "expected-revision",
    "fixture-reference",
    "fixtureReference",
    "teams-setup-handle",
    "teamsSetupHandle",
    "github-setup-handle",
    "githubSetupHandle",
    "capability",
    "capabilities",
];
const REVISION_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "revision",
    "if-match",
    "expected-revision",
];

const CONNECTOR_TYPES: &[&str] = &["json-mock", "teams", "github-public-issues"];
const CREATE_FIELDS: &[&str] = &[
    "connectorType",
    "fixtureReference",
    "teamsSetupHandle",
    "githubSetupHandle",
    "capabilities",
];
const UPDATE_FIELDS: &[&str] = &[
    "fixtureReference",
    "teamsSetupHandle",
    "githubSetupHandle",
    "capabilities",
];

pub fn dispatch_connector(
    parsed: &ParsedArgs,
    context: &CommandContext,
) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    let is_group = |word: &str| matches!(word, "connector" | "connectors");
    match words.as_slice() {
        [group, "catalog"] if is_group(group) => connector_catalog(parsed, context),
        [group, "list"] if is_group(group) => installation_list(parsed, context),
        [group, "show", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            installation_show(parsed, context, &inst)
        }
        [group, "status", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            installation_show(parsed, context, &inst)
        }
        [group, "status", inst, run] if is_group(group) => {
            let (inst, run) = ((*inst).to_string(), (*run).to_string());
            run_show(parsed, context, &inst, &run)
        }
        [group, "create"] if is_group(group) => installation_create(parsed, context),
        [group, "update", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            installation_update(parsed, context, &inst)
        }
        [group, "enable", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            installation_toggle(parsed, context, &inst, true)
        }
        [group, "disable", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            installation_toggle(parsed, context, &inst, false)
        }
        [group, action @ ("delete" | "remove"), inst] if is_group(group) => {
            let _ = action;
            let inst = (*inst).to_string();
            installation_delete(parsed, context, &inst)
        }
        [group, "sync", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            connector_sync(parsed, context, &inst)
        }
        [group, "run"] if is_group(group) => Err(CliError::usage(
            "A run subcommand is required: list, show/status/read, or retry (or 'connector sync <installation>', alias 'connector run <installation>').",
        )),
        [group, "run", sub @ ("show" | "status" | "read"), inst, run] if is_group(group) => {
            let _ = sub;
            let (inst, run) = ((*inst).to_string(), (*run).to_string());
            run_show(parsed, context, &inst, &run)
        }
        [group, "run", "list", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            run_list(parsed, context, &inst)
        }
        [group, "run", "retry", inst, run] if is_group(group) => {
            let (inst, run) = ((*inst).to_string(), (*run).to_string());
            run_retry(parsed, context, &inst, &run)
        }
        [group, "run", inst] if is_group(group) => {
            let inst = (*inst).to_string();
            if matches!(inst.as_str(), "list" | "show" | "status" | "read" | "retry") {
                return Err(CliError::usage(format!(
                    "Connector run '{inst}' needs an installation handle: 'connector run {inst} <installation> ...'."
                )));
            }
            connector_sync(parsed, context, &inst)
        }
        [group, ..] if is_group(group) => Err(CliError::usage(format!(
            "Unknown command '{}'. Run with --help for usage.",
            words.join(" ")
        ))),
        _ => Err(CliError::usage(
            "Unknown connector command. Run with --help for usage.",
        )),
    }
}

fn connector_catalog(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(&[], "connector catalog")?;
    let dto = extract_dto(parsed, false, "connector catalog")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    crate::commands::require_ready(context)?;
    let success = api_request(context, "GET", "/v1/connectors/catalog", &[], None)?;
    let body = sanitize(&success.body);
    let text = render_catalog(&body);
    Ok(outcome_of(success, body, text))
}

fn offset_of(parsed: &ParsedArgs) -> Result<u32, CliError> {
    match parsed.option("offset") {
        Some(raw) => {
            let value: u32 = raw.parse().map_err(|_| {
                CliError::usage("Option --offset must be a number from 0 to 10000.")
            })?;
            if value > 10_000 {
                return Err(CliError::usage(
                    "Option --offset must be a number from 0 to 10000.",
                ));
            }
            Ok(value)
        }
        None => Ok(0),
    }
}

fn installation_list(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(LIST_OPTIONS, "connector list")?;
    let limit = crate::commands::parse_limit(parsed)?;
    let offset = offset_of(parsed)?;
    let dto = extract_dto(parsed, false, "connector list")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!(
        "{}?limit={limit}&offset={offset}",
        installations_path(&handle)
    );
    let success = api_get_scoped(context, &path, &handle, &revision)?;
    let body = cited(&success.body, &handle, &revision);
    let text = render_installation_list(&body);
    Ok(outcome_of(success, body, text))
}

fn installation_show(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "connector show")?;
    check_handle(installation, "installation")?;
    let dto = extract_dto(parsed, false, "connector show")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let success = fetch_installation(context, &handle, &revision, installation)?;
    let body = cited(&success.body, &handle, &revision);
    let text = render_installation(&body);
    Ok(outcome_of(success, body, text))
}

fn installation_create(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(CREATE_OPTIONS, "connector create")?;
    let dto = extract_dto(parsed, false, "connector create")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    let object = dto.as_ref().map(dto_object).transpose()?;
    if let Some(dto_ref) = dto.as_ref() {
        reject_unknown_fields(&dto_ref.body, CREATE_FIELDS, "connector create")?;
    }
    // The create route accepts no idempotency key; a supplied one is
    // validated for shape but deliberately not presented as honoured.
    let _ = idempotency_key(parsed, dto.as_ref())?;
    let connector_type = merged_string(
        parsed,
        &["connector-type", "connectorType"],
        object,
        "connectorType",
        "connectorType",
    )?
    .unwrap_or_else(|| "json-mock".to_string());
    if !CONNECTOR_TYPES.contains(&connector_type.as_str()) {
        return Err(CliError::new(
            EXIT_USAGE,
            "INPUT_INVALID",
            "Connector type must be json-mock, teams, or github-public-issues; nothing was sent.",
        ));
    }
    let fixture_reference = merged_string(
        parsed,
        &["fixture-reference", "fixtureReference"],
        object,
        "fixtureReference",
        "fixtureReference",
    )?;
    let teams_handle = merged_string(
        parsed,
        &["teams-setup-handle", "teamsSetupHandle"],
        object,
        "teamsSetupHandle",
        "teamsSetupHandle",
    )?;
    let github_handle = merged_string(
        parsed,
        &["github-setup-handle", "githubSetupHandle"],
        object,
        "githubSetupHandle",
        "githubSetupHandle",
    )?;
    let capabilities = capabilities_of(parsed, object)?;
    validate_create_fields(
        &connector_type,
        fixture_reference.as_deref(),
        teams_handle.as_deref(),
        github_handle.as_deref(),
    )?;
    let mut body = json!({
        "connectorType": connector_type,
        "capabilities": capabilities.unwrap_or_else(|| vec!["inbound-import".to_string()]),
    });
    if let Some(value) = fixture_reference {
        body["fixtureReference"] = Value::String(value);
    }
    if let Some(value) = teams_handle {
        body["teamsSetupHandle"] = Value::String(value);
    }
    if let Some(value) = github_handle {
        body["githubSetupHandle"] = Value::String(value);
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let success = api_request(
        context,
        "POST",
        &installations_path(&handle),
        &scoped_headers(&handle, &revision),
        Some(&body),
    )?;
    let cited_body = cited(&success.body, &handle, &revision);
    let text = render_installation(&cited_body);
    Ok(outcome_of(success, cited_body, text))
}

fn validate_create_fields(
    connector_type: &str,
    fixture_reference: Option<&str>,
    teams_handle: Option<&str>,
    github_handle: Option<&str>,
) -> Result<(), CliError> {
    let invalid = |message: &str| CliError::new(EXIT_USAGE, "INPUT_INVALID", message.to_string());
    if let Some(reference) = fixture_reference {
        if reference.len() > 512 {
            return Err(invalid(
                "Input fixtureReference exceeds 512 characters; nothing was sent.",
            ));
        }
    }
    for handle in [teams_handle, github_handle].into_iter().flatten() {
        if !(10..=128).contains(&handle.len()) {
            return Err(invalid(
                "Operator setup handles are 10 to 128 characters; nothing was sent.",
            ));
        }
    }
    match connector_type {
        "teams" if teams_handle.is_none() => Err(invalid(
            "A teams installation requires --input with teamsSetupHandle (or --teams-setup-handle); nothing was sent.",
        )),
        "github-public-issues" if github_handle.is_none() => Err(invalid(
            "A github-public-issues installation requires --input with githubSetupHandle (or --github-setup-handle); nothing was sent.",
        )),
        "json-mock" if fixture_reference.is_none() => Err(invalid(
            "A json-mock installation requires --input with fixtureReference (or --fixture-reference); nothing was sent.",
        )),
        _ => Ok(()),
    }
}

fn installation_update(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(UPDATE_OPTIONS, "connector update")?;
    check_handle(installation, "installation")?;
    let dto = extract_dto(parsed, false, "connector update")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
        reject_unknown_fields(&dto.body, UPDATE_FIELDS, "connector update")?;
    }
    let object = dto.as_ref().map(dto_object).transpose()?;
    let fixture_reference = merged_string(
        parsed,
        &["fixture-reference", "fixtureReference"],
        object,
        "fixtureReference",
        "fixtureReference",
    )?;
    let teams_handle = merged_string(
        parsed,
        &["teams-setup-handle", "teamsSetupHandle"],
        object,
        "teamsSetupHandle",
        "teamsSetupHandle",
    )?;
    let github_handle = merged_string(
        parsed,
        &["github-setup-handle", "githubSetupHandle"],
        object,
        "githubSetupHandle",
        "githubSetupHandle",
    )?;
    let capabilities = capabilities_of(parsed, object)?;
    if fixture_reference.is_none()
        && teams_handle.is_none()
        && github_handle.is_none()
        && capabilities.is_none()
    {
        return Err(CliError::usage(
            "Connector update needs a change: --input with fixtureReference/capabilities/setup handle, or the matching flags. Nothing was sent.",
        ));
    }
    if fixture_reference
        .as_deref()
        .is_some_and(|value| value.len() > 512)
    {
        return Err(CliError::new(
            EXIT_USAGE,
            "INPUT_INVALID",
            "Input fixtureReference exceeds 512 characters; nothing was sent.",
        ));
    }
    for handle in [&teams_handle, &github_handle].into_iter().flatten() {
        if !(10..=128).contains(&handle.len()) {
            return Err(CliError::new(
                EXIT_USAGE,
                "INPUT_INVALID",
                "Operator setup handles are 10 to 128 characters; nothing was sent.",
            ));
        }
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let expected = match installation_revision(parsed, dto.as_ref())? {
        Some(value) if value >= 1 => value,
        Some(_) => {
            return Err(CliError::usage(
                "Expected installation revision must be a positive integer.",
            ));
        }
        None => {
            let current = fetch_installation(context, &handle, &revision, installation)?;
            body_revision(&current.body, "revision").ok_or_else(|| {
                CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The installation response carried no revision.",
                )
            })?
        }
    };
    let mut body = json!({ "expectedRevision": expected });
    if let Some(value) = fixture_reference {
        body["fixtureReference"] = Value::String(value);
    }
    if let Some(value) = teams_handle {
        body["teamsSetupHandle"] = Value::String(value);
    }
    if let Some(value) = github_handle {
        body["githubSetupHandle"] = Value::String(value);
    }
    if let Some(values) = capabilities {
        body["capabilities"] = json!(values);
    }
    let success = api_request(
        context,
        "PUT",
        &installation_path(&handle, installation),
        &scoped_headers(&handle, &revision),
        Some(&body),
    )?;
    let cited_body = cited(&success.body, &handle, &revision);
    let text = render_installation(&cited_body);
    Ok(outcome_of(success, cited_body, text))
}

fn installation_toggle(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
    enabled: bool,
) -> Result<Outcome, CliError> {
    let command = if enabled {
        "connector enable"
    } else {
        "connector disable"
    };
    parsed.reject_foreign_options(REVISION_OPTIONS, command)?;
    check_handle(installation, "installation")?;
    let dto = extract_dto(parsed, false, command)?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
        reject_unknown_fields(&dto.body, &[], command)?;
    }
    let (handle, revision) = scoped(parsed, context, dto.as_ref())?;
    let expected = match installation_revision(parsed, dto.as_ref())? {
        Some(value) if value >= 1 => value,
        Some(_) => {
            return Err(CliError::usage(
                "Expected installation revision must be a positive integer.",
            ));
        }
        None => {
            let current = fetch_installation(context, &handle, &revision, installation)?;
            body_revision(&current.body, "revision").ok_or_else(|| {
                CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The installation response carried no revision.",
                )
            })?
        }
    };
    let action = if enabled { "enable" } else { "disable" };
    let success = api_request(
        context,
        "POST",
        &format!("{}/{}", installation_path(&handle, installation), action),
        &scoped_headers(&handle, &revision),
        Some(&json!({ "expectedInstallationRevision": expected })),
    )?;
    let cited_body = cited(&success.body, &handle, &revision);
    let text = render_installation(&cited_body);
    Ok(outcome_of(success, cited_body, text))
}

fn installation_delete(
    parsed: &ParsedArgs,
    context: &CommandContext,
    installation: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "connector delete")?;
    check_handle(installation, "installation")?;
    let dto = extract_dto(parsed, false, "connector delete")?;
    if let Some(dto) = &dto {
        reject_secret_fields(&dto.body)?;
    }
    // Delete is refused, but only after the same readiness and project
    // resolution every scoped command performs: a stopped runtime is
    // exit 3 and an unknown project exit 7, never a bare refusal that
    // pretends the request was considered against a live runtime.
    let _ = scoped(parsed, context, dto.as_ref())?;
    Err(CliError::new(
        EXIT_DOMAIN,
        "CONNECTOR_DELETE_UNSUPPORTED",
        format!(
            "Connector installation {installation} was not deleted: the local API offers no installation deletion."
        ),
    )
    .with_guidance(
        "Disable it with 'connector disable <installation>' instead; disabling is the supported retirement.",
    ))
}
