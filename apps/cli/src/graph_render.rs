//! Human-readable rendering for graph and grounded-answer results.
//!
//! Text mode only: one plain line per fact, no ANSI, no padding. The JSON
//! envelope always carries the full server body; these lines cite the same
//! handles and revisions so a terminal reader sees the same binding.
use serde_json::Value;

fn text_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => "-".to_string(),
        Some(other) => other.to_string(),
    }
}

pub(crate) fn render_projection(
    body: &Value,
    handle: &str,
    catalog_revision: &str,
    state: &str,
    center: Option<&str>,
) -> String {
    let mut lines = Vec::new();
    lines.push(format!("Project: {handle}"));
    lines.push(format!("Catalog revision: {catalog_revision}"));
    lines.push(format!(
        "Source revision: {}",
        text_of(body.get("sourceRevision"))
    ));
    lines.push(format!(
        "Materialization revision: {}",
        text_of(body.get("materializationRevision"))
    ));
    lines.push(format!("As of: {}", text_of(body.get("asOf"))));
    lines.push(format!(
        "State: {state} (stale: {}; partial: {})",
        body.get("stale") == Some(&Value::Bool(true)),
        body.get("partial") == Some(&Value::Bool(true))
    ));
    if let Some(center) = center {
        lines.push(format!("Center node: {center} (depth 1)"));
    }
    let nodes = body.get("nodes").and_then(Value::as_array);
    let edges = body.get("edges").and_then(Value::as_array);
    let node_count = nodes.map_or(0, Vec::len);
    let edge_count = edges.map_or(0, Vec::len);
    if state == "empty" {
        if center.is_some() {
            lines.push(
                "No neighbors are visible for this node in the current projection.".to_string(),
            );
        } else {
            lines.push(
                "Graph is empty for this project: no nodes are visible in the current projection."
                    .to_string(),
            );
        }
    }
    lines.push(format!("Nodes ({node_count}):"));
    if let Some(nodes) = nodes {
        for node in nodes {
            lines.push(format!(
                "- {} \"{}\" {} lifecycle={} verification={} evidence={}",
                text_of(node.get("handle")),
                text_of(node.get("label")),
                text_of(node.get("semanticType")),
                text_of(node.get("lifecycleState")),
                text_of(node.get("verificationState")),
                text_of(node.get("evidenceCount")),
            ));
        }
    }
    lines.push(format!("Edges ({edge_count}):"));
    if let Some(edges) = edges {
        for edge in edges {
            lines.push(format!(
                "- {} -{}-> {} ({})",
                text_of(edge.get("sourceHandle")),
                text_of(edge.get("relationType")),
                text_of(edge.get("targetHandle")),
                text_of(edge.get("handle")),
            ));
        }
    }
    if let Some(page) = body.get("page") {
        lines.push(format!(
            "Page: nodeLimit={} edgeLimit={} hasMore={}",
            text_of(page.get("nodeLimit")),
            text_of(page.get("edgeLimit")),
            page.get("hasMore") == Some(&Value::Bool(true)),
        ));
    }
    lines.join("\n")
}

pub(crate) fn render_node(body: &Value, handle: &str, catalog_revision: &str) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "Node: {} \"{}\"",
        text_of(body.get("handle")),
        text_of(body.get("label"))
    ));
    lines.push(format!("Project: {handle}"));
    lines.push(format!("Catalog revision: {catalog_revision}"));
    lines.push(format!(
        "Semantic type: {}  Lifecycle: {}  Verification: {}  Provenance: {}",
        text_of(body.get("semanticType")),
        text_of(body.get("lifecycleState")),
        text_of(body.get("verificationState")),
        text_of(body.get("provenanceState")),
    ));
    lines.push(format!(
        "Evidence count: {}  Freshness: {}",
        text_of(body.get("evidenceCount")),
        text_of(body.get("freshness")),
    ));
    let relations = body.get("relations").and_then(Value::as_array);
    lines.push(format!("Relations ({}):", relations.map_or(0, Vec::len)));
    if let Some(relations) = relations {
        for relation in relations {
            lines.push(format!(
                "- {} {} {} \"{}\"",
                text_of(relation.get("relationType")),
                text_of(relation.get("direction")),
                text_of(relation.get("peerHandle")),
                text_of(relation.get("peerLabel")),
            ));
        }
    }
    for label in ["evidence", "lifecycle"] {
        let items = body.get(label).and_then(Value::as_array);
        lines.push(format!("{label} ({}):", items.map_or(0, Vec::len)));
        if let Some(items) = items {
            for item in items {
                lines.push(format!("- {}", text_of(Some(item))));
            }
        }
    }
    lines.join("\n")
}

pub(crate) fn render_link(
    body: &Value,
    handle: &str,
    catalog_revision: &str,
    node: &str,
    link: &str,
    state: &str,
) -> String {
    let mut lines = Vec::new();
    let heading = if link == "evidence" {
        "Evidence"
    } else {
        "Lifecycle"
    };
    lines.push(format!("{heading} for node {node}"));
    lines.push(format!("Project: {handle}"));
    lines.push(format!("Catalog revision: {catalog_revision}"));
    lines.push(format!(
        "Projection: {}  State: {state} (stale: {})",
        text_of(body.get("projectionVersion")),
        body.get("stale") == Some(&Value::Bool(true)),
    ));
    let items = body.get("items").and_then(Value::as_array);
    lines.push(format!("Items ({}):", items.map_or(0, Vec::len)));
    if state == "empty" {
        lines.push(
            if link == "evidence" {
                "No evidence items are available for this node in the current projection."
            } else {
                "No lifecycle items are recorded for this node in the current projection."
            }
            .to_string(),
        );
    }
    if let Some(items) = items {
        for item in items {
            lines.push(format!("- {item}"));
        }
    }
    lines.join("\n")
}

pub(crate) fn render_answer(
    body: &Value,
    handle: &str,
    catalog_revision: &str,
    state: &str,
) -> String {
    let mut lines = Vec::new();
    lines.push(format!("Answer (state: {state})"));
    lines.push(text_of(body.get("text")));
    lines.push(format!("Project: {handle}"));
    lines.push(format!("Catalog revision: {catalog_revision}"));
    let meta = body.get("meta").cloned().unwrap_or(Value::Null);
    lines.push(format!(
        "Source revision: {}  As of: {}",
        text_of(meta.get("sourceRevision")),
        text_of(meta.get("asOf")),
    ));
    if state == "abstained" {
        lines.push(
            "The answer abstained: no verified facts were found in this project for the question."
                .to_string(),
        );
    }
    let facts = body.get("facts").and_then(Value::as_array);
    lines.push(format!("Facts ({}):", facts.map_or(0, Vec::len)));
    if let Some(facts) = facts {
        for fact in facts {
            let cited = fact
                .get("citationIds")
                .and_then(Value::as_array)
                .map(|ids| {
                    ids.iter()
                        .map(|id| text_of(Some(id)))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            lines.push(format!(
                "- \"{}\" [{}] citations: {}",
                text_of(fact.get("label")),
                text_of(fact.get("status")),
                cited,
            ));
        }
    }
    let citations = body.get("citations").and_then(Value::as_array);
    lines.push(format!("Citations ({}):", citations.map_or(0, Vec::len)));
    if let Some(citations) = citations {
        for citation in citations {
            lines.push(format!(
                "- {} source={} \"{}\" offsets {}-{}",
                text_of(citation.get("id")),
                text_of(citation.get("sourceId")),
                text_of(citation.get("evidenceText")),
                text_of(citation.get("startOffset")),
                text_of(citation.get("endOffset")),
            ));
        }
    }
    if let Some(warnings) = body.get("warnings").and_then(Value::as_array) {
        if !warnings.is_empty() {
            let joined = warnings
                .iter()
                .map(|warning| text_of(Some(warning)))
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("Warnings: {joined}"));
        }
    }
    lines.join("\n")
}
