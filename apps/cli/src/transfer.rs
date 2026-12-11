//! Portable project transfer commands against the shared local runtime.
//!
//! `project export` downloads one project's portable archive to a local
//! file; `project import preview|apply|status|cancel` moves such an
//! archive into this installation. The archive bytes never enter stdout:
//! export streams them to a sibling temporary file, verifies size and
//! SHA-256 against the server-reported digest headers, and only then
//! renames the file into place, so a truncated or tampered download can
//! never be mistaken for a complete archive. Preview likewise hashes the
//! local file first and refuses to present a preview whose server-side
//! digest disagrees with the bytes that were sent. Apply is the only
//! mutating import step and requires an explicit `--confirm`; the server
//! additionally fences it under its maintenance epoch, and this client
//! never asks interactively.
//!
//! Import commands are top-level (the destination project does not exist
//! yet, so there is no `--project` scope to bind); export is bound to one
//! project by the usual request-local scoped intent. Archive contents are
//! plaintext and integrity-checked, not encrypted: the server's preview
//! response carries the plaintext warning and this client relays it.

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{json, Value};

use crate::args::{InputSource, ParsedArgs};
use crate::commands::{
    api_error_from_response, api_request, require_ready, scoped_project, ApiSuccess, CommandContext,
};
use crate::envelope::{
    CliError, Outcome, EXIT_DOMAIN, EXIT_NOT_READY, EXIT_UNEXPECTED, EXIT_USAGE,
};
use crate::http;
use crate::notes::check_handle;
use crate::sha256::Sha256;

/// The portable contract's complete-archive cap; larger inputs are refused
/// before a single byte is uploaded.
const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

const EXPORT_OPTIONS: &[&str] = &["project", "catalog-revision", "output", "confirm"];
const APPLY_OPTIONS: &[&str] = &["confirm"];
const NO_OPTIONS: &[&str] = &[];

pub fn dispatch_transfer(
    parsed: &ParsedArgs,
    context: &CommandContext,
) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["project", "export"] => project_export(parsed, context),
        ["project", "import", "preview"] => import_preview(parsed, context),
        ["project", "import", "apply", token] => import_apply(parsed, context, token),
        ["project", "import", "status" | "result", token] => import_status(parsed, context, token),
        ["project", "import", "cancel", token] => import_cancel(parsed, context, token),
        ["project", "export", ..] => Err(CliError::usage(
            "'project export' takes no positional arguments; pass --output <zip>.",
        )),
        ["project", "import"] => Err(CliError::usage(
            "'project import' requires a subcommand: preview, apply, status, or cancel.",
        )),
        ["project", "import", action]
            if matches!(*action, "apply" | "status" | "result" | "cancel") =>
        {
            Err(CliError::usage(format!(
                "'project import {action}' requires an import token from a preview."
            )))
        }
        ["project", "import", ..] => Err(CliError::usage(
            "Unknown 'project import' subcommand. Use preview, apply, status, or cancel.",
        )),
        _ => Err(CliError::usage(
            "Unknown transfer command. Run with --help for usage.",
        )),
    }
}

fn http_failure(error: &http::HttpError) -> CliError {
    match error {
        http::HttpError::ConnectRefused => CliError::new(
            EXIT_NOT_READY,
            "RUNTIME_UNAVAILABLE",
            "The local API listener refused the connection.",
        )
        .with_guidance("Run 'projecta runtime start' to start it."),
        http::HttpError::Timeout => CliError::new(
            EXIT_UNEXPECTED,
            "API_REQUEST_TIMEOUT",
            "The local API request timed out.",
        ),
        http::HttpError::TooLarge => CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            "The local API response exceeded the size limit.",
        ),
        other => CliError::new(EXIT_UNEXPECTED, "API_REQUEST_FAILED", other.describe()),
    }
}

fn json_outcome(response: http::ApiResponse) -> Result<ApiSuccess, CliError> {
    if (200..300).contains(&response.status) {
        let body: Value = if response.body.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&response.body).map_err(|_| {
                CliError::new(
                    EXIT_UNEXPECTED,
                    "API_RESPONSE_INVALID",
                    "The local API returned a successful response that was not JSON.",
                )
            })?
        };
        let request_id = response.header("X-Request-Id").or_else(|| {
            body.get("requestId")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        return Ok(ApiSuccess {
            body,
            request_id,
            operation_id: response.header("X-Operation-Id"),
            status: response.status,
        });
    }
    Err(api_error_from_response(&response))
}

fn outcome(success: ApiSuccess, text: String) -> Outcome {
    Outcome::new(success.body.clone(), text)
        .with_correlation(success.request_id.clone(), success.operation_id.clone())
}

fn confirmed(parsed: &ParsedArgs, command: &str) -> Result<(), CliError> {
    if parsed
        .option("confirm")
        .is_some_and(|value| value == "true")
    {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "'{command}' requires an explicit --confirm flag; nothing was sent."
        )))
    }
}

fn reject_input(parsed: &ParsedArgs, command: &str) -> Result<(), CliError> {
    if parsed.input.is_some() {
        return Err(CliError::usage(format!(
            "Option --input is not valid for '{command}'."
        )));
    }
    Ok(())
}

fn import_token(token: &str) -> Result<String, CliError> {
    check_handle(token, "import token")?;
    Ok(token.to_string())
}

fn sha256_of_file(path: &Path) -> Result<(String, u64), CliError> {
    let mut file = std::fs::File::open(path).map_err(|error| {
        CliError::new(
            EXIT_USAGE,
            "INPUT_READ_FAILED",
            format!("Could not read input file '{}': {error}", path.display()),
        )
    })?;
    let mut hasher = Sha256::new();
    let mut total: u64 = 0;
    let mut chunk = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut chunk).map_err(|error| {
            CliError::new(
                EXIT_USAGE,
                "INPUT_READ_FAILED",
                format!("Could not read input file '{}': {error}", path.display()),
            )
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&chunk[..read]);
        total += read as u64;
    }
    Ok((crate::sha256::to_hex(&hasher.finalize()), total))
}

fn output_path(parsed: &ParsedArgs) -> Result<PathBuf, CliError> {
    let raw = parsed.options.get("output").ok_or_else(|| {
        CliError::usage("Option --output <zip> is required for 'project export'.")
    })?;
    let path = PathBuf::from(raw);
    if path.as_os_str().is_empty() {
        return Err(CliError::usage(
            "Option --output requires a non-empty file path.",
        ));
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(CliError::usage(format!(
                "Output directory '{}' does not exist.",
                parent.display()
            )));
        }
    }
    if path.symlink_metadata().is_ok() {
        return Err(CliError::new(
            EXIT_USAGE,
            "OUTPUT_EXISTS",
            format!(
                "Output path '{}' already exists; choose a new path instead of overwriting an archive.",
                path.display()
            ),
        ));
    }
    Ok(path)
}

fn temporary_sibling(output: &Path) -> PathBuf {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::SeqCst);
    let marker = format!(".part-{}-{sequence}", std::process::id());
    let mut name = output.file_name().map_or_else(
        || "export".to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    name.push_str(&marker);
    output.with_file_name(name)
}

fn project_export(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(EXPORT_OPTIONS, "project export")?;
    reject_input(parsed, "project export")?;
    confirmed(parsed, "project export")?;
    let output = output_path(parsed)?;
    let (handle, revision) = scoped_project(parsed, context, None, None)?;
    let temp = temporary_sibling(&output);
    let body = serde_json::to_vec(&json!({"confirmed": true})).map_err(|error| {
        CliError::new(
            EXIT_UNEXPECTED,
            "API_REQUEST_FAILED",
            format!("Could not serialize the request body: {error}"),
        )
    })?;
    let path = format!(
        "/v1/projects/{}/exports",
        http::encode_path_segment(&handle)
    );
    let headers = crate::notes::scoped_headers(&handle, &revision);
    let response = {
        let mut file = std::fs::File::create(&temp).map_err(|error| {
            CliError::new(
                EXIT_UNEXPECTED,
                "EXPORT_WRITE_FAILED",
                format!(
                    "Could not create the export file '{}': {error}",
                    temp.display()
                ),
            )
        })?;
        let result = http::request_to_writer(
            context.api_port,
            "POST",
            &path,
            &headers,
            Some(&body),
            MAX_ARCHIVE_BYTES,
            &mut file,
        );
        // The file must be flushed/closed before it is hashed or renamed.
        drop(file);
        result
    };
    let (head, written) = match response {
        Ok(pair) => pair,
        Err(http::HttpError::TooLarge) => {
            let _ = std::fs::remove_file(&temp);
            return Err(CliError::new(
                EXIT_DOMAIN,
                "EXPORT_TOO_LARGE",
                "The portable archive exceeds the supported size limit; nothing was kept.",
            ));
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temp);
            return Err(http_failure(&error));
        }
    };
    let request_id = head.header("X-Request-Id");
    let discard = |error: CliError| {
        let _ = std::fs::remove_file(&temp);
        error
    };
    if !(200..300).contains(&head.status) {
        // The error body streamed into the temp file; surface the server's
        // finite problem document, then discard the bytes.
        let problem = std::fs::read(&temp).unwrap_or_default();
        let truncated = problem.iter().take(64 * 1024).copied().collect::<Vec<u8>>();
        let error = api_error_from_response(&http::ApiResponse {
            status: head.status,
            headers: head.headers.clone(),
            body: truncated,
        });
        return Err(discard(error));
    }
    let content_type = head.header("Content-Type").unwrap_or_default();
    if !content_type
        .to_ascii_lowercase()
        .contains("application/zip")
    {
        return Err(discard(
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                "The export response was not a portable archive.",
            )
            .with_correlation(request_id, None, None),
        ));
    }
    let reported_sha = head.header("X-Projecta-Export-SHA256").unwrap_or_default();
    let reported_size: Option<u64> = head
        .header("X-Projecta-Export-Size-Bytes")
        .and_then(|value| value.trim().parse().ok());
    let sha_well_formed = reported_sha.len() == 64
        && reported_sha
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !sha_well_formed || reported_size.is_none() {
        return Err(discard(
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                "The export response carried no usable archive digest or size.",
            )
            .with_correlation(request_id, None, None),
        ));
    }
    let (actual_sha, actual_size) = sha256_of_file(&temp).map_err(|mut error| {
        error = error.with_correlation(request_id.clone(), None, None);
        let _ = std::fs::remove_file(&temp);
        error
    })?;
    if actual_size != written || Some(actual_size) != reported_size || actual_sha != reported_sha {
        return Err(discard(CliError::new(
            EXIT_UNEXPECTED,
            "EXPORT_INTEGRITY_MISMATCH",
            "The downloaded archive does not match the server-reported size and SHA-256; it was discarded.",
        )
        .with_correlation(request_id, None, None)));
    }
    std::fs::rename(&temp, &output).map_err(|error| {
        let _ = std::fs::remove_file(&temp);
        CliError::new(
            EXIT_UNEXPECTED,
            "EXPORT_WRITE_FAILED",
            format!(
                "Could not store the export file '{}': {error}",
                output.display()
            ),
        )
    })?;
    let result = json!({
        "projectHandle": handle,
        "catalogRevision": revision,
        "scope": {"projectHandle": handle, "catalogRevision": revision},
        "outputPath": output.display().to_string(),
        "sizeBytes": actual_size,
        "sha256": actual_sha,
        "verified": true,
    });
    let text = render_export(&result);
    Ok(Outcome::new(result, text).with_correlation(request_id, head.header("X-Operation-Id")))
}

fn import_preview(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(NO_OPTIONS, "project import preview")?;
    let source = parsed.input.clone().ok_or_else(|| {
        CliError::usage(
            "Option --input <zip> is required for 'project import preview' (use '-' for stdin).",
        )
    })?;
    require_ready(context)?;
    // Two passes over a file (hash, then upload) keep even a maximum-size
    // archive out of memory; stdin is buffered under the same cap because
    // it cannot be re-read.
    let (local_sha, local_size, response) = match &source {
        InputSource::File(path) => {
            let (sha, size) = sha256_of_file(path)?;
            check_archive_size(size)?;
            let mut file = std::fs::File::open(path).map_err(|error| {
                CliError::new(
                    EXIT_USAGE,
                    "INPUT_READ_FAILED",
                    format!("Could not read input file '{}': {error}", path.display()),
                )
            })?;
            let response = http::request_with_reader(
                context.api_port,
                "POST",
                "/v1/imports/previews",
                &[],
                "application/zip",
                size,
                &mut file,
            )
            .map_err(|error| http_failure(&error))?;
            (sha, size, response)
        }
        InputSource::Stdin => {
            let mut bytes: Vec<u8> = Vec::new();
            std::io::stdin()
                .lock()
                .take(MAX_ARCHIVE_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| {
                    CliError::new(
                        EXIT_USAGE,
                        "INPUT_READ_FAILED",
                        format!("Could not read input from stdin: {error}"),
                    )
                })?;
            let size = bytes.len() as u64;
            check_archive_size(size)?;
            let sha = crate::sha256::hex_digest(&bytes);
            let mut cursor = Cursor::new(bytes);
            let response = http::request_with_reader(
                context.api_port,
                "POST",
                "/v1/imports/previews",
                &[],
                "application/zip",
                size,
                &mut cursor,
            )
            .map_err(|error| http_failure(&error))?;
            (sha, size, response)
        }
    };
    let success = json_outcome(response)?;
    let server_sha = success
        .body
        .get("archiveSha256")
        .and_then(Value::as_str)
        .unwrap_or("");
    let server_size = success.body.get("sizeBytes").and_then(Value::as_u64);
    if server_sha != local_sha || server_size != Some(local_size) {
        return Err(CliError::new(
            EXIT_UNEXPECTED,
            "IMPORT_INTEGRITY_MISMATCH",
            "The server preview digest does not match the archive bytes that were sent.",
        )
        .with_correlation(
            success.request_id.clone(),
            success.operation_id.clone(),
            None,
        ));
    }
    let mut result = success.body.clone();
    if let Some(object) = result.as_object_mut() {
        object.insert("verified".to_string(), Value::Bool(true));
    }
    let text = render_preview(&result);
    Ok(Outcome::new(result, text)
        .with_correlation(success.request_id.clone(), success.operation_id.clone()))
}

fn check_archive_size(size: u64) -> Result<(), CliError> {
    if size == 0 {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "IMPORT_PACKAGE_INVALID",
            "The archive is empty; nothing was sent.",
        ));
    }
    if size > MAX_ARCHIVE_BYTES {
        return Err(CliError::new(
            EXIT_DOMAIN,
            "IMPORT_TOO_LARGE",
            "The archive exceeds the supported portable size limit; nothing was sent.",
        ));
    }
    Ok(())
}

fn import_apply(
    parsed: &ParsedArgs,
    context: &CommandContext,
    token: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(APPLY_OPTIONS, "project import apply")?;
    reject_input(parsed, "project import apply")?;
    confirmed(parsed, "project import apply")?;
    let token = import_token(token)?;
    require_ready(context)?;
    let path = format!(
        "/v1/imports/previews/{}/apply",
        http::encode_path_segment(&token)
    );
    let success = api_request(
        context,
        "POST",
        &path,
        &[],
        Some(&json!({"confirmed": true})),
    )?;
    let text = render_apply(&success.body);
    Ok(outcome(success, text))
}

fn import_status(
    parsed: &ParsedArgs,
    context: &CommandContext,
    token: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(NO_OPTIONS, "project import status")?;
    reject_input(parsed, "project import status")?;
    let token = import_token(token)?;
    require_ready(context)?;
    let path = format!("/v1/imports/{}", http::encode_path_segment(&token));
    let success = api_request(context, "GET", &path, &[], None)?;
    let text = render_status(&success.body);
    Ok(outcome(success, text))
}

fn import_cancel(
    parsed: &ParsedArgs,
    context: &CommandContext,
    token: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(NO_OPTIONS, "project import cancel")?;
    reject_input(parsed, "project import cancel")?;
    let token = import_token(token)?;
    require_ready(context)?;
    let path = format!("/v1/imports/previews/{}", http::encode_path_segment(&token));
    let success = api_request(context, "DELETE", &path, &[], None)?;
    let result = json!({
        "importId": token,
        "cancelled": true,
    });
    let text = format!("Import preview {token} cancelled; the staged archive was discarded.");
    Ok(Outcome::new(result, text)
        .with_correlation(success.request_id.clone(), success.operation_id.clone()))
}

fn text_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn render_export(result: &Value) -> String {
    format!(
        "Exported portable project archive.\nPath: {}\nSize: {} bytes\nSHA-256: {}\nVerified against the server-reported digest.",
        text_field(result, "outputPath"),
        result
            .get("sizeBytes")
            .and_then(Value::as_u64)
            .map_or_else(|| "?".to_string(), |size| size.to_string()),
        text_field(result, "sha256"),
    )
}

fn render_preview(result: &Value) -> String {
    let mut lines = vec![
        format!("Import preview {}.", text_field(result, "importId")),
        format!(
            "Project: {} ({})",
            text_field(result, "projectName"),
            text_field(result, "projectId")
        ),
        format!("Export: {}", text_field(result, "exportId")),
        format!(
            "Size: {} bytes",
            result
                .get("sizeBytes")
                .and_then(Value::as_u64)
                .map_or_else(|| "?".to_string(), |size| size.to_string())
        ),
        format!("SHA-256: {}", text_field(result, "archiveSha256")),
        format!(
            "Destination action: {}",
            text_field(result, "destinationAction")
        ),
    ];
    if let Some(counts) = result.get("counts").and_then(Value::as_object) {
        let mut keys: Vec<&String> = counts.keys().collect();
        keys.sort();
        for key in keys {
            if let Some(count) = counts.get(key).and_then(Value::as_u64) {
                lines.push(format!("{key}: {count}"));
            }
        }
    }
    if !text_field(result, "plaintextWarning").is_empty() {
        lines.push(text_field(result, "plaintextWarning").to_string());
    }
    lines.push("Verified: the server preview digest matches the sent archive.".to_string());
    lines.join("\n")
}

fn render_apply(result: &Value) -> String {
    let already = result
        .get("alreadyImported")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let heading = if already {
        "Archive already imported; no second copy was created."
    } else {
        "Project imported."
    };
    let mut lines = vec![
        heading.to_string(),
        format!(
            "Project: {} ({})",
            text_field(result, "projectName"),
            text_field(result, "projectId")
        ),
        format!(
            "Restart required: {}",
            result
                .get("restartRequired")
                .and_then(Value::as_bool)
                .map_or_else(|| "?".to_string(), |value| value.to_string())
        ),
    ];
    if !text_field(result, "nextAction").is_empty() {
        lines.push(text_field(result, "nextAction").to_string());
    }
    lines.join("\n")
}

fn render_status(result: &Value) -> String {
    let mut lines = vec![
        format!(
            "Import {}: {}.",
            text_field(result, "importId"),
            text_field(result, "status")
        ),
        format!(
            "Project: {} ({})",
            text_field(result, "projectName"),
            text_field(result, "projectId")
        ),
    ];
    if !text_field(result, "failureCode").is_empty() {
        lines.push(format!("Failure: {}", text_field(result, "failureCode")));
    }
    lines.join("\n")
}
