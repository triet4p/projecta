//! Graph and grounded-question commands against the shared local runtime.
//!
//! Every command is bound to one project by a request-local scoped intent
//! (opaque handle plus catalog revision), exactly like the other project
//! commands; a question or traversal is never issued outside that declared
//! scope and never falls back to the Desktop's stored selection. Graph
//! reads use the server's finite projection only: page limits are explicit,
//! neighborhood traversal is one hop, and this client never rebuilds
//! inference or widens the projection on its own. Answers are read-only:
//! the client forwards the question and surfaces the server's grounded
//! answer, its citations, or its abstention. It makes no model call itself.
//!
//! The outcomes stay distinct on purpose. An empty projection and an
//! abstained answer are successful domain outcomes with an explicit state;
//! a stale projection or catalog revision is exit 6; an unavailable
//! Semantic Core is the server's 503 surfaced as exit 8. None of these is
//! ever presented as another.

use serde_json::{json, Map, Value};

use crate::args::ParsedArgs;
use crate::commands::{api_request, ApiSuccess, CommandContext};
use crate::envelope::{CliError, Outcome, EXIT_DOMAIN, EXIT_STALE, EXIT_UNEXPECTED, EXIT_USAGE};
use crate::graph_render::{render_answer, render_link, render_node, render_projection};
use crate::http;
use crate::notes::{api_get_scoped, check_handle, extract_dto, outcome, scoped, scoped_headers};

const SCOPED_OPTIONS: &[&str] = &["project", "catalog-revision"];
const PROJECTION_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "limit",
    "node-limit",
    "nodeLimit",
    "edge-limit",
    "edgeLimit",
    "projection-revision",
    "projectionRevision",
];
const NEIGHBOR_OPTIONS: &[&str] = &[
    "project",
    "catalog-revision",
    "limit",
    "edge-limit",
    "edgeLimit",
    "depth",
    "projection-revision",
    "projectionRevision",
];
const QA_OPTIONS: &[&str] = &["project", "catalog-revision", "limit", "question"];

pub fn dispatch_graph(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["graph", "list"] => graph_list(parsed, context),
        ["graph", "show"] => graph_list(parsed, context),
        ["graph", "show", node] => {
            let node = (*node).to_string();
            graph_node(parsed, context, &node)
        }
        ["graph", "node", node] => {
            let node = (*node).to_string();
            graph_node(parsed, context, &node)
        }
        ["graph", "node", "show", node] => {
            let node = (*node).to_string();
            graph_node(parsed, context, &node)
        }
        ["graph", "neighbors", node]
        | ["graph", "neighbours", node]
        | ["graph", "neighborhood", node]
        | ["graph", "neighbourhood", node] => {
            let node = (*node).to_string();
            graph_neighbors(parsed, context, &node)
        }
        ["graph", "evidence", node] => {
            let node = (*node).to_string();
            graph_link(parsed, context, &node, "evidence")
        }
        ["graph", "lifecycle", node] => {
            let node = (*node).to_string();
            graph_link(parsed, context, &node, "lifecycle")
        }
        ["graph", "evidence"]
        | ["graph", "lifecycle"]
        | ["graph", "neighbors"]
        | ["graph", "neighbours"]
        | ["graph", "neighborhood"]
        | ["graph", "neighbourhood"]
        | ["graph", "node"] => Err(CliError::usage(
            "A graph node handle is required; run 'projecta graph list' to see handles.",
        )),
        ["graph"] => Err(CliError::usage(
            "A graph subcommand is required: list, show, neighbors, evidence, or lifecycle.",
        )),
        [_, action, ..] => Err(CliError::usage(format!(
            "Unknown command 'graph {action}'. Run with --help for usage."
        ))),
        _ => Err(CliError::usage(
            "Unknown graph command. Run with --help for usage.",
        )),
    }
}

pub fn dispatch_qa(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    let words: Vec<&str> = parsed.positionals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["qa", "ask", ..] | ["ask", ..] => qa_ask(parsed, context),
        ["qa"] => Err(CliError::usage(
            "A question command is required: 'projecta qa ask' with a question.",
        )),
        [group, action, ..] => Err(CliError::usage(format!(
            "Unknown command '{group} {action}'. Run with --help for usage."
        ))),
        [group] => Err(CliError::usage(format!(
            "Unknown command '{group}'. Run with --help for usage."
        ))),
        _ => Err(CliError::usage(
            "Unknown question command. Run with --help for usage.",
        )),
    }
}

/// The distinct value supplied for one option under any of its spellings.
/// Two different spellings carrying different values disagree instead of
/// silently picking one.
fn option_any(
    parsed: &ParsedArgs,
    names: &[&str],
    label: &str,
) -> Result<Option<String>, CliError> {
    let mut found: Option<String> = None;
    for name in names {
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
    Ok(found)
}

fn parse_bounded(
    parsed: &ParsedArgs,
    names: &[&str],
    label: &str,
    min: u32,
    max: u32,
    option_label: &str,
) -> Result<Option<u32>, CliError> {
    match option_any(parsed, names, label)? {
        None => Ok(None),
        Some(raw) => match raw.parse::<u32>() {
            Ok(value) if (min..=max).contains(&value) => Ok(Some(value)),
            _ => Err(CliError::usage(format!(
                "Option {option_label} must be a number from {min} to {max}."
            ))),
        },
    }
}

/// The projection revision a caller pins a graph read to, validated to the
/// server's published charset so it can never break out of its query slot.
fn projection_revision(parsed: &ParsedArgs) -> Result<Option<String>, CliError> {
    match option_any(
        parsed,
        &["projection-revision", "projectionRevision"],
        "the projection revision",
    )? {
        None => Ok(None),
        Some(value)
            if !value.is_empty()
                && value.len() <= 128
                && value
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-')) =>
        {
            Ok(Some(value))
        }
        Some(_) => Err(CliError::usage(
            "Option --projection-revision must use only letters, numbers, '.', '_' or '-'.",
        )),
    }
}

fn check_node_handle(handle: &str) -> Result<(), CliError> {
    check_handle(handle, "node")?;
    if handle.contains(['/', '\\', '?', '#']) || handle.contains("://") {
        return Err(CliError::usage(
            "The node handle must be an opaque handle from 'graph list', not a raw resource name.",
        ));
    }
    Ok(())
}

fn stale_error(success: &ApiSuccess, what: &str) -> CliError {
    let revision = success
        .body
        .get("sourceRevision")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let message = match revision {
        Some(revision) => format!(
            "The {what} is stale (source revision {revision}); refusing to present it as current."
        ),
        None => format!("The {what} is stale; refusing to present it as current."),
    };
    CliError::new(
        EXIT_STALE,
        "GRAPH_PROJECTION_STALE",
        message,
    )
    .with_guidance("Re-run the command to read the current projection; this client never rebuilds it implicitly.")
    .with_correlation(success.request_id.clone(), success.operation_id.clone(), Some(success.status))
}

/// Cite the binding every graph/Q&A result carries: the project handle it
/// was read for and the catalog revision that handle was resolved against,
/// next to the server's own source revision in the body.
fn cite_scope(body: &Value, handle: &str, catalog_revision: &str) -> Value {
    let mut cited = body.clone();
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

fn set_state(body: &mut Value, state: &str) {
    if let Some(object) = body.as_object_mut() {
        object.insert("state".to_string(), Value::String(state.to_string()));
        object.insert("graphState".to_string(), Value::String(state.to_string()));
    }
}

fn require_object<'a>(body: &'a Value, what: &str) -> Result<&'a Map<String, Value>, CliError> {
    body.as_object().ok_or_else(|| {
        CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            format!("The local API returned a {what} that was not an object."),
        )
    })
}

fn projection_counts(body: &Value) -> Result<(usize, usize), CliError> {
    let nodes = body.get("nodes").and_then(Value::as_array).ok_or_else(|| {
        CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            "The graph projection carried no node list.",
        )
    })?;
    let edges = body.get("edges").and_then(Value::as_array).ok_or_else(|| {
        CliError::new(
            EXIT_UNEXPECTED,
            "API_RESPONSE_INVALID",
            "The graph projection carried no edge list.",
        )
    })?;
    Ok((nodes.len(), edges.len()))
}

fn graph_list(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(PROJECTION_OPTIONS, "graph list")?;
    let node_limit = parse_bounded(
        parsed,
        &["node-limit", "nodeLimit", "limit"],
        "the node limit",
        1,
        100,
        "--node-limit",
    )?
    .unwrap_or(50);
    let edge_limit = parse_bounded(
        parsed,
        &["edge-limit", "edgeLimit"],
        "the edge limit",
        1,
        200,
        "--edge-limit",
    )?
    .unwrap_or(100);
    let pinned = projection_revision(parsed)?;
    let dto = extract_dto(parsed, false, "graph list")?;
    let (handle, catalog_revision) = scoped(parsed, context, dto.as_ref())?;
    let mut path = format!(
        "/v1/projects/{}/graph?nodeLimit={node_limit}&edgeLimit={edge_limit}",
        http::encode_path_segment(&handle)
    );
    if let Some(revision) = &pinned {
        path.push_str(&format!("&projectionRevision={revision}"));
    }
    let success = api_get_scoped(context, &path, &handle, &catalog_revision)?;
    if success.body.get("stale") == Some(&Value::Bool(true)) {
        return Err(stale_error(&success, "graph projection"));
    }
    let (node_count, edge_count) = projection_counts(&success.body)?;
    let state = if node_count == 0 && edge_count == 0 {
        "empty"
    } else {
        "available"
    };
    let mut body = cite_scope(&success.body, &handle, &catalog_revision);
    set_state(&mut body, state);
    let text = render_projection(&body, &handle, &catalog_revision, state, None);
    Ok(outcome(success, text).with_result(body))
}

fn graph_neighbors(
    parsed: &ParsedArgs,
    context: &CommandContext,
    node: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(NEIGHBOR_OPTIONS, "graph neighbors")?;
    check_node_handle(node)?;
    let depth = parse_bounded(parsed, &["depth"], "the depth", 1, 100, "--depth")?;
    if let Some(depth) = depth {
        if depth != 1 {
            return Err(CliError::usage(
                "Option --depth must be 1: graph neighbors returns one finite hop and never traverses further implicitly.",
            ));
        }
    }
    let edge_limit = parse_bounded(
        parsed,
        &["edge-limit", "edgeLimit", "limit"],
        "the edge limit",
        1,
        100,
        "--edge-limit",
    )?
    .unwrap_or(100);
    let pinned = projection_revision(parsed)?;
    let dto = extract_dto(parsed, false, "graph neighbors")?;
    let (handle, catalog_revision) = scoped(parsed, context, dto.as_ref())?;
    let mut path = format!(
        "/v1/projects/{}/graph/neighborhood/{}?edgeLimit={edge_limit}",
        http::encode_path_segment(&handle),
        http::encode_path_segment(node)
    );
    if let Some(revision) = &pinned {
        path.push_str(&format!("&projectionRevision={revision}"));
    }
    let success = api_get_scoped(context, &path, &handle, &catalog_revision)?;
    if success.body.get("stale") == Some(&Value::Bool(true)) {
        return Err(stale_error(&success, "graph projection"));
    }
    let (_node_count, edge_count) = projection_counts(&success.body)?;
    let state = if edge_count == 0 {
        "empty"
    } else {
        "available"
    };
    let mut body = cite_scope(&success.body, &handle, &catalog_revision);
    set_state(&mut body, state);
    if let Some(object) = body.as_object_mut() {
        object.insert("nodeHandle".to_string(), Value::String(node.to_string()));
        object.insert("depth".to_string(), Value::from(1));
    }
    let text = render_projection(&body, &handle, &catalog_revision, state, Some(node));
    Ok(outcome(success, text).with_result(body))
}

fn graph_node(
    parsed: &ParsedArgs,
    context: &CommandContext,
    node: &str,
) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(SCOPED_OPTIONS, "graph show")?;
    check_node_handle(node)?;
    let dto = extract_dto(parsed, false, "graph show")?;
    let (handle, catalog_revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!(
        "/v1/projects/{}/graph/nodes/{}",
        http::encode_path_segment(&handle),
        http::encode_path_segment(node)
    );
    let success = api_get_scoped(context, &path, &handle, &catalog_revision)?;
    require_object(&success.body, "graph node detail")?;
    let mut body = cite_scope(&success.body, &handle, &catalog_revision);
    set_state(&mut body, "available");
    let text = render_node(&body, &handle, &catalog_revision);
    Ok(outcome(success, text).with_result(body))
}

fn graph_link(
    parsed: &ParsedArgs,
    context: &CommandContext,
    node: &str,
    link: &str,
) -> Result<Outcome, CliError> {
    let command = format!("graph {link}");
    parsed.reject_foreign_options(SCOPED_OPTIONS, &command)?;
    check_node_handle(node)?;
    let dto = extract_dto(parsed, false, &command)?;
    let (handle, catalog_revision) = scoped(parsed, context, dto.as_ref())?;
    let path = format!(
        "/v1/projects/{}/graph/nodes/{}/{link}",
        http::encode_path_segment(&handle),
        http::encode_path_segment(node)
    );
    let success = api_get_scoped(context, &path, &handle, &catalog_revision)?;
    if success.body.get("stale") == Some(&Value::Bool(true)) {
        return Err(stale_error(
            &success,
            &format!("graph {link} for this node"),
        ));
    }
    let items = success
        .body
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            CliError::new(
                EXIT_UNEXPECTED,
                "API_RESPONSE_INVALID",
                format!("The graph {link} response carried no item list."),
            )
        })?;
    let state = if items.is_empty() {
        "empty"
    } else {
        "available"
    };
    let mut body = cite_scope(&success.body, &handle, &catalog_revision);
    set_state(&mut body, state);
    let text = render_link(&body, &handle, &catalog_revision, node, link, state);
    Ok(outcome(success, text).with_result(body))
}

fn qa_ask(parsed: &ParsedArgs, context: &CommandContext) -> Result<Outcome, CliError> {
    parsed.reject_foreign_options(QA_OPTIONS, "qa ask")?;
    let dto = extract_dto(parsed, false, "qa ask")?;
    let question = qa_question(parsed, dto.as_ref())?;
    let limit = qa_limit(parsed, dto.as_ref())?;
    if let Some(dto) = &dto {
        if let Some(object) = dto.body.as_object() {
            for key in object.keys() {
                if !matches!(key.as_str(), "question" | "limit") {
                    return Err(CliError::new(
                        EXIT_USAGE,
                        "INPUT_INVALID",
                        format!("Input field '{key}' is not part of the question DTO."),
                    ));
                }
            }
        }
    }
    let (handle, catalog_revision) = scoped(parsed, context, dto.as_ref())?;
    let headers = scoped_headers(&handle, &catalog_revision);
    let request_body = json!({"question": question, "limit": limit});
    let success = api_request(
        context,
        "POST",
        "/v1/project-context/answers",
        &headers,
        Some(&request_body),
    )?;
    require_object(&success.body, "answer")?;
    if success.body.get("meta").and_then(|meta| meta.get("stale")) == Some(&Value::Bool(true)) {
        return Err(CliError::new(
            EXIT_STALE,
            "STALE_PROJECTION",
            "The answer projection is stale; refusing to present it as current.",
        )
        .with_guidance("Re-run the command to read the current projection; this client never rebuilds it implicitly.")
        .with_correlation(success.request_id.clone(), success.operation_id.clone(), Some(success.status)));
    }
    check_grounded(&success)?;
    let abstained = success.body.get("abstained") == Some(&Value::Bool(true));
    let complete = success.body.get("complete") == Some(&Value::Bool(true));
    let state = if abstained {
        "abstained"
    } else if complete {
        "answered"
    } else {
        "incomplete"
    };
    let mut body = cite_scope(&success.body, &handle, &catalog_revision);
    set_state(&mut body, state);
    let text = render_answer(&body, &handle, &catalog_revision, state);
    Ok(outcome(success, text).with_result(body))
}

fn qa_question(parsed: &ParsedArgs, dto: Option<&crate::notes::Dto>) -> Result<String, CliError> {
    let mut candidates: Vec<String> = Vec::new();
    if let Some(flag) = parsed.option("question").filter(|value| !value.is_empty()) {
        candidates.push(flag);
    }
    let rest: Vec<&str> = match parsed.positionals.first().map(String::as_str) {
        Some("qa") => parsed
            .positionals
            .iter()
            .skip(2)
            .map(String::as_str)
            .collect(),
        _ => parsed
            .positionals
            .iter()
            .skip(1)
            .map(String::as_str)
            .collect(),
    };
    if !rest.is_empty() {
        candidates.push(rest.join(" "));
    }
    if let Some(dto) = dto {
        match dto.body.get("question") {
            Some(Value::String(text)) if !text.is_empty() => candidates.push(text.clone()),
            Some(Value::String(_)) => {}
            Some(_) => {
                return Err(CliError::new(
                    EXIT_USAGE,
                    "INPUT_INVALID",
                    "Input field 'question' must be a string.",
                ));
            }
            None => {}
        }
    }
    let mut distinct: Vec<&str> = Vec::new();
    for candidate in &candidates {
        if !distinct.contains(&candidate.as_str()) {
            distinct.push(candidate);
        }
    }
    if distinct.len() > 1 {
        return Err(CliError::usage(
            "Specify the question only once: as positional text, with --question, or in --input.",
        ));
    }
    let question = distinct.first().copied().unwrap_or_default().to_string();
    if question.trim().is_empty() {
        return Err(CliError::usage(
            "A question is required: pass it as positional text, with --question, or in --input.",
        ));
    }
    Ok(question)
}

fn qa_limit(parsed: &ParsedArgs, dto: Option<&crate::notes::Dto>) -> Result<u32, CliError> {
    if let Some(value) = parse_bounded(parsed, &["limit"], "the answer limit", 1, 100, "--limit")? {
        return Ok(value);
    }
    if let Some(dto) = dto {
        match dto.body.get("limit") {
            None => return Ok(50),
            Some(value) => {
                let parsed_limit = value
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .or_else(|| value.as_str().and_then(|text| text.parse::<u32>().ok()));
                return match parsed_limit {
                    Some(limit) if (1..=100).contains(&limit) => Ok(limit),
                    _ => Err(CliError::new(
                        EXIT_USAGE,
                        "INPUT_INVALID",
                        "Input field 'limit' must be a number from 1 to 100.",
                    )),
                };
            }
        }
    }
    Ok(50)
}

/// A grounded answer cites every fact it states. An answer that claims
/// facts without citations — or citations no fact points at — is refused
/// here rather than relayed as if it were grounded.
fn check_grounded(success: &ApiSuccess) -> Result<(), CliError> {
    let facts = success
        .body
        .get("facts")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_answer(success, "carried no fact list"))?;
    let citations = success
        .body
        .get("citations")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_answer(success, "carried no citation list"))?;
    let abstained = success.body.get("abstained") == Some(&Value::Bool(true));
    let refusal = |message: String| {
        CliError::new(EXIT_DOMAIN, "ANSWER_WITHOUT_EVIDENCE", message).with_correlation(
            success.request_id.clone(),
            success.operation_id.clone(),
            Some(success.status),
        )
    };
    if abstained && !facts.is_empty() {
        return Err(refusal(
            "The answer abstains but still states facts; refusing to present it as grounded."
                .to_string(),
        ));
    }
    if !abstained && !facts.is_empty() && citations.is_empty() {
        return Err(refusal(
            "The answer states facts without any citations; refusing to present it as grounded."
                .to_string(),
        ));
    }
    let known: Vec<Option<&str>> = citations
        .iter()
        .map(|citation| citation.get("id").and_then(Value::as_str))
        .collect();
    for fact in facts {
        let stated = fact
            .get("citationIds")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if stated.is_empty() {
            return Err(refusal(
                "An answer fact carries no citation; refusing to present it as grounded."
                    .to_string(),
            ));
        }
        for citation_id in stated {
            let wanted = citation_id.as_str();
            if !known
                .iter()
                .any(|known| *known == wanted && wanted.is_some())
            {
                return Err(refusal(
                    "An answer fact cites evidence the answer did not return; refusing to present it as grounded.".to_string(),
                ));
            }
        }
    }
    Ok(())
}

fn invalid_answer(success: &ApiSuccess, detail: &str) -> CliError {
    CliError::new(
        EXIT_UNEXPECTED,
        "API_RESPONSE_INVALID",
        format!("The local API answer {detail}."),
    )
    .with_correlation(
        success.request_id.clone(),
        success.operation_id.clone(),
        Some(success.status),
    )
}

trait OutcomeResult {
    fn with_result(self, result: Value) -> Outcome;
}

impl OutcomeResult for Outcome {
    fn with_result(self, result: Value) -> Self {
        Self { result, ..self }
    }
}
