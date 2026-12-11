//! Shared validation and projection helpers for connector commands:
//! secret-like field refusal, response sanitization, DTO/flag merging,
//! and revision resolution. Nothing here talks to the API except the
//! installation read used to resolve a missing expected revision.

use serde_json::{json, Map, Value};

use crate::args::ParsedArgs;
use crate::commands::CommandContext;
use crate::envelope::{CliError, Outcome, EXIT_STALE, EXIT_UNEXPECTED, EXIT_USAGE};
use crate::http;
use crate::notes::{api_get_scoped, expected_revision, Dto};

pub(crate) fn installations_path(handle: &str) -> String {
    format!(
        "/v1/projects/{}/connectors/installations",
        http::encode_path_segment(handle)
    )
}

pub(crate) fn installation_path(handle: &str, installation: &str) -> String {
    format!(
        "{}/{}",
        installations_path(handle),
        http::encode_path_segment(installation)
    )
}

pub(crate) fn runs_path(handle: &str, installation: &str) -> String {
    format!("{}/runs", installation_path(handle, installation))
}

pub(crate) fn run_path(handle: &str, installation: &str, run: &str) -> String {
    format!(
        "{}/{}",
        runs_path(handle, installation),
        http::encode_path_segment(run)
    )
}
pub(crate) const CAPABILITIES: &[&str] = &[
    "inbound-import",
    "resource-fetch",
    "identity-hint",
    "cancellation",
];
fn is_secret_like_key(key: &str) -> bool {
    if key == "secretConfigured" {
        return false;
    }
    let lower = key.to_ascii_lowercase();
    [
        "token",
        "secret",
        "password",
        "passwd",
        "apikey",
        "api_key",
        "api-key",
        "accesskey",
        "access_key",
        "credential",
        "privatekey",
        "private_key",
        "private-key",
        "authorization",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Refuse secret-like input members anywhere in the DTO. The message
/// names no key and no value, and nothing has been sent when it fires.
pub(crate) fn reject_secret_fields(value: &Value) -> Result<(), CliError> {
    match value {
        Value::Object(object) => {
            for (key, nested) in object {
                if is_secret_like_key(key) {
                    return Err(CliError::new(
                        EXIT_USAGE,
                        "INPUT_INVALID",
                        "Input carries a secret-like field; connector secrets are configured through operator setup, never through this client. Nothing was sent.",
                    ));
                }
                reject_secret_fields(nested)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                reject_secret_fields(item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Strip secret-like members (and operator setup handles, which the
/// server never projects back) from a response before either output
/// mode renders it. `secretConfigured` is a boolean status, kept.
pub(crate) fn sanitize(value: &Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut clean = Map::new();
            for (key, nested) in object {
                let lower = key.to_ascii_lowercase();
                if is_secret_like_key(key) || lower.ends_with("setuphandle") {
                    continue;
                }
                clean.insert(key.clone(), sanitize(nested));
            }
            Value::Object(clean)
        }
        Value::Array(items) => Value::Array(items.iter().map(sanitize).collect()),
        other => other.clone(),
    }
}

pub(crate) fn cited(body: &Value, handle: &str, catalog_revision: &str) -> Value {
    let mut cited = sanitize(body);
    if let Some(object) = cited.as_object_mut() {
        object.insert(
            "catalogRevision".to_string(),
            Value::String(catalog_revision.to_string()),
        );
        object
            .entry("projectHandle".to_string())
            .or_insert_with(|| Value::String(handle.to_string()));
        object.insert(
            "scope".to_string(),
            json!({
                "projectHandle": handle,
                "catalogRevision": catalog_revision,
            }),
        );
    }
    cited
}

pub(crate) fn outcome_of(
    success: crate::commands::ApiSuccess,
    body: Value,
    text: String,
) -> Outcome {
    Outcome::new(body, text).with_correlation(success.request_id, success.operation_id)
}

pub(crate) fn reject_unknown_fields(
    body: &Value,
    allowed: &[&str],
    command: &str,
) -> Result<(), CliError> {
    if let Some(object) = body.as_object() {
        if object.keys().any(|key| !allowed.contains(&key.as_str())) {
            return Err(CliError::new(
                EXIT_USAGE,
                "INPUT_INVALID",
                format!(
                    "Input for '{command}' carries fields this command does not accept; nothing was sent."
                ),
            ));
        }
    }
    Ok(())
}

pub(crate) fn dto_object(dto: &Dto) -> Result<&Map<String, Value>, CliError> {
    dto.body.as_object().ok_or_else(|| {
        CliError::new(
            EXIT_USAGE,
            "INPUT_INVALID",
            "Input JSON must be an object DTO.",
        )
    })
}

fn string_field(object: &Map<String, Value>, key: &str) -> Option<String> {
    match object.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

fn u64_value(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.trim().parse::<u64>().ok(),
        _ => None,
    }
}

fn u64_field(object: &Map<String, Value>, key: &str) -> Option<u64> {
    object.get(key).and_then(u64_value)
}

/// One string value from a flag (any spelling) or a DTO field. Two
/// different supplied values disagree instead of one silently winning.
pub(crate) fn merged_string(
    parsed: &ParsedArgs,
    flag_names: &[&str],
    object: Option<&Map<String, Value>>,
    dto_key: &str,
    label: &str,
) -> Result<Option<String>, CliError> {
    let mut found: Option<String> = None;
    for name in flag_names {
        if let Some(value) = parsed.option(name).filter(|value| !value.is_empty()) {
            match &found {
                Some(existing) if existing != &value => {
                    return Err(CliError::usage(format!(
                        "Options for {label} disagree; supply the value only once."
                    )));
                }
                _ => found = Some(value),
            }
        }
    }
    if let Some(dto_value) = object.and_then(|object| string_field(object, dto_key)) {
        match &found {
            Some(existing) if existing != &dto_value => {
                return Err(CliError::usage(format!(
                    "The {label} flag and the input DTO disagree; supply it only once."
                )));
            }
            _ => found = Some(dto_value),
        }
    }
    Ok(found)
}

pub(crate) fn capabilities_of(
    parsed: &ParsedArgs,
    object: Option<&Map<String, Value>>,
) -> Result<Option<Vec<String>>, CliError> {
    let mut from_flag: Option<Vec<String>> = None;
    for name in ["capability", "capabilities"] {
        if let Some(raw) = parsed.option(name).filter(|value| !value.is_empty()) {
            let values: Vec<String> = raw
                .split(',')
                .map(|part| part.trim().to_string())
                .filter(|part| !part.is_empty())
                .collect();
            match &from_flag {
                Some(existing) if existing != &values => {
                    return Err(CliError::usage(
                        "Options --capability and --capabilities disagree; supply the value only once.",
                    ));
                }
                _ => from_flag = Some(values),
            }
        }
    }
    let mut from_dto: Option<Vec<String>> = None;
    if let Some(raw) = object.and_then(|object| object.get("capabilities")) {
        let Some(items) = raw.as_array() else {
            return Err(CliError::new(
                EXIT_USAGE,
                "INPUT_INVALID",
                "Input capabilities must be an array of strings; nothing was sent.",
            ));
        };
        let mut values = Vec::new();
        for item in items {
            let Some(text) = item.as_str() else {
                return Err(CliError::new(
                    EXIT_USAGE,
                    "INPUT_INVALID",
                    "Input capabilities must be an array of strings; nothing was sent.",
                ));
            };
            values.push(text.to_string());
        }
        from_dto = Some(values);
    }
    let chosen = match (from_flag, from_dto) {
        (Some(flag), Some(dto)) => {
            if flag != dto {
                return Err(CliError::usage(
                    "The capability flags and the input DTO disagree; supply them only once.",
                ));
            }
            Some(flag)
        }
        (flag, dto) => flag.or(dto),
    };
    if let Some(values) = &chosen {
        if values.is_empty()
            || values
                .iter()
                .any(|value| !CAPABILITIES.contains(&value.as_str()))
        {
            return Err(CliError::new(
                EXIT_USAGE,
                "INPUT_INVALID",
                "Connector capabilities must be a non-empty subset of inbound-import, resource-fetch, identity-hint, cancellation; nothing was sent.",
            ));
        }
    }
    Ok(chosen)
}

pub(crate) fn installation_revision(
    parsed: &ParsedArgs,
    dto: Option<&Dto>,
) -> Result<Option<u64>, CliError> {
    if let Some(text) = expected_revision(parsed, dto)? {
        return match text.parse::<u64>() {
            Ok(value) => Ok(Some(value)),
            Err(_) => Ok(None),
        };
    }
    match dto {
        Some(dto) => match dto_object(dto) {
            Ok(object) => Ok(u64_field(object, "expectedInstallationRevision")
                .or_else(|| u64_field(object, "expectedRevision"))),
            Err(error) => Err(error),
        },
        None => Ok(None),
    }
}

pub(crate) fn run_revision(
    parsed: &ParsedArgs,
    object: Option<&Map<String, Value>>,
) -> Result<Option<u64>, CliError> {
    let mut found: Option<u64> = None;
    for name in ["run-revision", "expected-run-revision"] {
        if let Some(raw) = parsed.option(name).filter(|value| !value.is_empty()) {
            let value: u64 = raw.parse().map_err(|_| {
                CliError::usage("Option --run-revision must be a positive integer.")
            })?;
            if value == 0 {
                return Err(CliError::usage(
                    "Option --run-revision must be a positive integer.",
                ));
            }
            match found {
                Some(existing) if existing != value => {
                    return Err(CliError::usage(
                        "Options --run-revision and --expected-run-revision disagree.",
                    ));
                }
                _ => found = Some(value),
            }
        }
    }
    if let Some(dto_value) = object.and_then(|object| u64_field(object, "expectedRunRevision")) {
        match found {
            Some(existing) if existing != dto_value => {
                return Err(CliError::usage(
                    "The run revision flag and the input DTO disagree; supply it only once.",
                ));
            }
            _ => found = Some(dto_value),
        }
    }
    Ok(found)
}

pub(crate) fn body_revision(body: &Value, key: &str) -> Option<u64> {
    body.get(key).and_then(u64_value)
}

pub(crate) fn fetch_installation(
    context: &CommandContext,
    handle: &str,
    revision: &str,
    installation: &str,
) -> Result<crate::commands::ApiSuccess, CliError> {
    api_get_scoped(
        context,
        &installation_path(handle, installation),
        handle,
        revision,
    )
}

pub(crate) fn enabled_of(body: &Value) -> Result<bool, CliError> {
    match body.get("enabled") {
        Some(Value::Bool(flag)) => Ok(*flag),
        _ => Err(CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            "The installation response carried no enabled state.",
        )),
    }
}

pub(crate) fn disabled_error(installation: &str) -> CliError {
    CliError::new(
        EXIT_STALE,
        "CONNECTOR_DISABLED",
        format!("Connector installation {installation} is disabled; nothing was run."),
    )
    .with_guidance("Enable it first with 'connector enable' (or check 'connector show').")
}
