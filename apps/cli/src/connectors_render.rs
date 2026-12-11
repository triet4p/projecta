//! Human-readable rendering for connector catalog, installation, and run
//! results.
//!
//! Text mode only: one plain line per fact, no ANSI. Fields are picked
//! explicitly from the server projection, never dumped raw, so a value the
//! server did not intend for display cannot reach the terminal here.
use serde_json::Value;

fn text_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => "-".to_string(),
        Some(Value::Bool(flag)) => flag.to_string(),
        Some(other) => other.to_string(),
    }
}

fn list_of(value: Option<&Value>) -> String {
    match value.and_then(Value::as_array) {
        Some(items) if !items.is_empty() => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<&str>>()
            .join(", "),
        _ => "-".to_string(),
    }
}

pub(crate) fn render_catalog(body: &Value) -> String {
    let items = body.get("items").and_then(Value::as_array);
    let count = items.map_or(0, Vec::len);
    let mut lines = vec![format!("Connector catalog ({count}):")];
    if let Some(items) = items {
        for item in items {
            lines.push(format!(
                "- {} ({}) capabilities: {}; limits: {}; {}",
                text_of(item.get("connectorType")),
                text_of(item.get("setupMode")),
                list_of(item.get("capabilities")),
                text_of(item.get("limits")),
                text_of(item.get("consentGuidance")),
            ));
        }
    }
    lines.join("\n")
}

fn installation_lines(item: &Value, lines: &mut Vec<String>) {
    lines.push(format!("Installation: {}", text_of(item.get("handle"))));
    lines.push(format!(
        "Connector type: {}",
        text_of(item.get("connectorType"))
    ));
    lines.push(format!(
        "Capabilities: {}",
        list_of(item.get("capabilities"))
    ));
    lines.push(format!("Enabled: {}", text_of(item.get("enabled"))));
    lines.push(format!("Revision: {}", text_of(item.get("revision"))));
    lines.push(format!(
        "Secret configured: {}",
        text_of(item.get("secretConfigured"))
    ));
    lines.push(format!(
        "Fixture configured: {}",
        text_of(item.get("fixtureConfigured"))
    ));
    lines.push(format!(
        "Setup status: {}",
        text_of(item.get("setupStatus"))
    ));
}

pub(crate) fn render_installation(body: &Value) -> String {
    let mut lines = Vec::new();
    installation_lines(body, &mut lines);
    lines.join("\n")
}

pub(crate) fn render_installation_list(body: &Value) -> String {
    let items = body.get("items").and_then(Value::as_array);
    let count = items.map_or(0, Vec::len);
    let mut lines = vec![format!("Connector installations ({count}):")];
    if let Some(items) = items {
        for item in items {
            lines.push(format!(
                "- {} type={} enabled={} revision={} capabilities={} setup={}",
                text_of(item.get("handle")),
                text_of(item.get("connectorType")),
                text_of(item.get("enabled")),
                text_of(item.get("revision")),
                list_of(item.get("capabilities")),
                text_of(item.get("setupStatus")),
            ));
        }
    }
    lines.push(format!("Next offset: {}", text_of(body.get("nextOffset"))));
    lines.join("\n")
}

pub(crate) fn render_run(body: &Value) -> String {
    let mut lines = vec![
        format!("Run: {}", text_of(body.get("handle"))),
        format!("State: {}", text_of(body.get("state"))),
        format!("Events: {}", text_of(body.get("eventCount"))),
        format!("Replays: {}", text_of(body.get("replayCount"))),
        format!("Failure code: {}", text_of(body.get("failureCode"))),
        format!(
            "Dead letter available: {}",
            text_of(body.get("deadLetterAvailable"))
        ),
        format!("Revision: {}", text_of(body.get("revision"))),
        format!("Started: {}", text_of(body.get("startedAt"))),
        format!("Terminal: {}", text_of(body.get("terminalAt"))),
    ];
    if body.get("cursorBeforeDigest").is_some() || body.get("cursorAfterDigest").is_some() {
        lines.push(format!(
            "Cursor digest: {} -> {}",
            text_of(body.get("cursorBeforeDigest")),
            text_of(body.get("cursorAfterDigest")),
        ));
    }
    lines.join("\n")
}

pub(crate) fn render_run_list(body: &Value) -> String {
    let items = body.get("items").and_then(Value::as_array);
    let count = items.map_or(0, Vec::len);
    let mut lines = vec![format!("Connector runs ({count}):")];
    if let Some(items) = items {
        for item in items {
            lines.push(format!(
                "- {} state={} events={} replays={} revision={}",
                text_of(item.get("handle")),
                text_of(item.get("state")),
                text_of(item.get("eventCount")),
                text_of(item.get("replayCount")),
                text_of(item.get("revision")),
            ));
        }
    }
    lines.join("\n")
}
