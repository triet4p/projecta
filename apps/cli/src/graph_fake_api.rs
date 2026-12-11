//! Fake graph and answer routes for the fixture runtime: two projects with
//! evidence, one empty project, and deterministic stale/unavailable
//! triggers. The shapes mirror the server projection contracts (finite
//! pages, revision-bound handles, grounded answers with citations) and the
//! scoped-intent refusal, so the client wiring is exercised end to end
//! without a real service tree.
use crate::fake_runtime_tests::{problem, HANDLE_A, HANDLE_B, HANDLE_C, REVISION};
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) const NODE_ALPHA: &str = "node-h-alpha-0001";
pub(crate) const NODE_BETA: &str = "node-h-beta-0002";
pub(crate) const NODE_GAMMA: &str = "node-h-gamma-0003";
pub(crate) const NODE_BRAVO: &str = "node-h-bravo-0011";
pub(crate) const NODE_DELTA: &str = "node-h-delta-0012";
pub(crate) const NODE_STALE: &str = "node-h-stale-0099";
pub(crate) const NODE_DOWN: &str = "node-h-down-0098";
const CURRENT_PROJECTION: &str = "proj-r-current-0001";
const AS_OF: &str = "2026-08-10T00:00:00Z";

fn node(handle: &str, label: &str, semantic_type: &str, evidence_count: u64) -> Value {
    json!({
        "handle": handle,
        "label": label,
        "semanticType": semantic_type,
        "lifecycleState": "current",
        "verificationState": "asserted",
        "provenanceState": "source-backed",
        "direction": null,
        "evidenceCount": evidence_count,
        "projectScope": "selected",
        "dates": {"validFrom": null, "validTo": null, "recordedAt": AS_OF},
        "availableActions": [],
    })
}

fn edge(handle: &str, source: &str, target: &str, relation: &str, evidence: u64) -> Value {
    json!({
        "handle": handle,
        "sourceHandle": source,
        "targetHandle": target,
        "relationType": relation,
        "direction": "source-to-target",
        "verificationState": "asserted",
        "provenanceState": "source-backed",
        "evidenceCount": evidence,
    })
}

fn project_nodes(handle: &str) -> Vec<Value> {
    match handle {
        HANDLE_A => vec![
            node(NODE_ALPHA, "Yêu cầu Alpha", "Requirement", 2),
            node(NODE_BETA, "Beta task", "Task", 1),
            node(NODE_GAMMA, "Gamma question", "Question", 0),
        ],
        HANDLE_B => vec![
            node(NODE_BRAVO, "Bravo requirement", "Requirement", 2),
            node(NODE_DELTA, "Delta task", "Task", 1),
        ],
        _ => Vec::new(),
    }
}

fn project_edges(handle: &str) -> Vec<Value> {
    match handle {
        HANDLE_A => vec![
            edge("edge-h-e1-0001", NODE_ALPHA, NODE_BETA, "dependsOn", 1),
            edge("edge-h-e2-0002", NODE_BETA, NODE_GAMMA, "blocks", 0),
        ],
        HANDLE_B => vec![edge(
            "edge-h-e3-0003",
            NODE_BRAVO,
            NODE_DELTA,
            "dependsOn",
            1,
        )],
        _ => Vec::new(),
    }
}

fn source_revision(handle: &str) -> &'static str {
    match handle {
        HANDLE_A => "source-a-1",
        HANDLE_B => "source-b-1",
        _ => "source-c-1",
    }
}

fn query_params(raw_path: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();
    if let Some(query) = raw_path.split_once('?').map(|(_, query)| query) {
        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                params.insert(key.to_string(), value.to_string());
            }
        }
    }
    params
}

fn query_int(params: &HashMap<String, String>, key: &str, default: usize) -> usize {
    params
        .get(key)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}

fn scoped_problem(
    headers: &HashMap<String, String>,
    path_handle: Option<&str>,
) -> Option<(u16, Value)> {
    let scoped_handle = headers.get("x-projecta-scoped-handle").map(String::as_str);
    let scoped_revision = headers
        .get("x-projecta-scoped-catalog-revision")
        .map(String::as_str);
    let known = matches!(scoped_handle, Some(HANDLE_A | HANDLE_B | HANDLE_C));
    let matches_path = path_handle.is_none_or(|handle| scoped_handle == Some(handle));
    if !known || scoped_revision != Some(REVISION) || !matches_path {
        return Some(problem(
            409,
            "PROJECT_SCOPE_STALE",
            "Project scope is not current",
            "Refresh the project catalog and retry with a current project scope.",
        ));
    }
    None
}

fn unavailable() -> (u16, Value) {
    problem(
        503,
        "SEMANTIC_CONTRACT_UNAVAILABLE",
        "Semantic Core is temporarily unavailable",
        "Semantic Core is temporarily unavailable.",
    )
}

fn node_not_found() -> (u16, Value) {
    problem(
        404,
        "RESOURCE_NOT_FOUND",
        "Not found",
        "graph node is not visible in this project",
    )
}

fn page(
    handle: &str,
    nodes: Vec<Value>,
    edges: Vec<Value>,
    node_limit: usize,
    edge_limit: usize,
    stale: bool,
) -> (u16, Value) {
    let has_more = nodes.len() > node_limit || edges.len() > edge_limit;
    let kept_nodes: Vec<Value> = nodes.into_iter().take(node_limit).collect();
    let kept_handles: Vec<&str> = kept_nodes
        .iter()
        .filter_map(|node| node.get("handle").and_then(Value::as_str))
        .collect();
    let kept_edges: Vec<Value> = edges
        .into_iter()
        .filter(|edge| {
            let source = edge.get("sourceHandle").and_then(Value::as_str);
            let target = edge.get("targetHandle").and_then(Value::as_str);
            source.is_some_and(|value| kept_handles.contains(&value))
                && target.is_some_and(|value| kept_handles.contains(&value))
        })
        .take(edge_limit)
        .collect();
    (
        200,
        json!({
            "projectionVersion": "s8.graph.v1",
            "requestId": "req-fake-graph",
            "projectHandle": handle,
            "sourceRevision": source_revision(handle),
            "materializationRevision": format!("materialized-{}-1", source_revision(handle).strip_prefix("source-").unwrap_or("x")),
            "asOf": AS_OF,
            "stale": stale,
            "partial": false,
            "nodes": kept_nodes,
            "edges": kept_edges,
            "page": {
                "nodeLimit": node_limit,
                "edgeLimit": edge_limit,
                "hasMore": has_more,
                "continuation": null,
                "expansionAvailable": true,
            },
            "filters": {
                "semanticTypes": [],
                "verificationStates": [],
                "lifecycleStates": [],
                "provenanceStates": [],
                "relationTypes": [],
                "evidence": "any",
            },
        }),
    )
}

fn projection_stale(params: &HashMap<String, String>) -> bool {
    params
        .get("projectionRevision")
        .is_some_and(|value| value != CURRENT_PROJECTION)
}

fn node_detail(handle: &str, node_handle: &str) -> Option<(u16, Value)> {
    if node_handle == NODE_DOWN {
        return Some(unavailable());
    }
    let nodes = project_nodes(handle);
    let Some(found) = nodes
        .iter()
        .find(|node| node.get("handle").and_then(Value::as_str) == Some(node_handle))
    else {
        return Some(node_not_found());
    };
    let mut detail = found.clone();
    if let Some(object) = detail.as_object_mut() {
        object.insert(
            "projectLabel".to_string(),
            Value::String(format!("Project {handle}")),
        );
        object.insert(
            "requestId".to_string(),
            Value::String("req-fake-graph".to_string()),
        );
        object.insert(
            "projectHandle".to_string(),
            Value::String(handle.to_string()),
        );
        object.insert("summary".to_string(), Value::Null);
        object.insert("sourceSummary".to_string(), Value::Null);
        object.insert(
            "freshness".to_string(),
            Value::String(
                if node_handle == NODE_GAMMA || node_handle == NODE_DELTA {
                    "unavailable"
                } else {
                    "available"
                }
                .to_string(),
            ),
        );
        let relations: Vec<Value> = project_edges(handle)
            .iter()
            .filter_map(|edge| {
                let source = edge.get("sourceHandle").and_then(Value::as_str)?;
                let target = edge.get("targetHandle").and_then(Value::as_str)?;
                if source == node_handle || target == node_handle {
                    let peer = if source == node_handle {
                        target
                    } else {
                        source
                    };
                    let peer_label = nodes
                        .iter()
                        .find(|item| item.get("handle").and_then(Value::as_str) == Some(peer))
                        .and_then(|item| item.get("label").and_then(Value::as_str))
                        .unwrap_or("-");
                    Some(json!({
                        "relationType": edge.get("relationType"),
                        "direction": edge.get("direction"),
                        "peerHandle": peer,
                        "peerLabel": peer_label,
                    }))
                } else {
                    None
                }
            })
            .collect();
        let evidence: Vec<Value> = match node_handle {
            NODE_ALPHA => vec![
                Value::String("Dùng MFA".to_string()),
                Value::String("Mọi tài khoản".to_string()),
            ],
            NODE_BRAVO => vec![Value::String("Ship Bravo weekly".to_string())],
            _ => Vec::new(),
        };
        let lifecycle: Vec<Value> = match node_handle {
            NODE_ALPHA | NODE_BRAVO => vec![Value::String(format!(
                "asserted at {AS_OF} (revision {})",
                source_revision(handle)
            ))],
            _ => Vec::new(),
        };
        object.insert("relations".to_string(), Value::Array(relations));
        object.insert("evidence".to_string(), Value::Array(evidence));
        object.insert("lifecycle".to_string(), Value::Array(lifecycle));
    }
    Some((200, detail))
}

fn link_items(handle: &str, node_handle: &str, link: &str) -> (u16, Value) {
    if node_handle == NODE_DOWN {
        return unavailable();
    }
    if node_handle == NODE_STALE {
        return (
            200,
            json!({
                "projectionVersion": "s8.graph.v1",
                "requestId": "req-fake-graph",
                "projectHandle": handle,
                "nodeHandle": node_handle,
                "stale": true,
                "items": [],
            }),
        );
    }
    if let Some((status, problem)) =
        node_detail(handle, node_handle).filter(|(status, _)| *status != 200)
    {
        return (status, problem);
    }
    let items: Vec<Value> = match (handle, node_handle, link) {
        (HANDLE_A, NODE_ALPHA, "evidence") => vec![
            json!({"sourceHandle": "note-h-a-src-1", "evidenceText": "Dùng MFA", "startOffset": 0, "endOffset": 7, "state": "available"}),
            json!({"sourceHandle": "note-h-a-src-2", "evidenceText": "Mọi tài khoản", "startOffset": 8, "endOffset": 21, "state": "available"}),
        ],
        (HANDLE_B, NODE_BRAVO, "evidence") => vec![
            json!({"sourceHandle": "note-h-b-src-1", "evidenceText": "Ship Bravo weekly", "startOffset": 0, "endOffset": 17, "state": "available"}),
        ],
        (_, NODE_ALPHA | NODE_BRAVO, "lifecycle") => vec![json!({
            "state": "asserted",
            "recordedAt": AS_OF,
            "sourceRevision": source_revision(handle),
        })],
        _ => Vec::new(),
    };
    (
        200,
        json!({
            "projectionVersion": "s8.graph.v1",
            "requestId": "req-fake-graph",
            "projectHandle": handle,
            "nodeHandle": node_handle,
            "stale": false,
            "items": items,
        }),
    )
}

fn answer_body(handle: &str, question: &str, limit: u64) -> (u16, Value) {
    let lowered = question.to_ascii_lowercase();
    if lowered.contains("unavailable") {
        return unavailable();
    }
    if lowered.contains("stale") {
        return problem(
            400,
            "STALE_PROJECTION",
            "Retrieval request failed",
            "retrieval request failed",
        );
    }
    let query_id = if lowered.contains("blocking") || lowered.contains("blocker") {
        "unresolved-blockers"
    } else if lowered.contains("history") || lowered.contains("changed") {
        "requirement-history"
    } else {
        "current-requirements"
    };
    let grounded: Option<(Value, Value, &str)> = match handle {
        HANDLE_A if lowered.contains("mfa") || lowered.contains("requirement") => {
            let fact = if query_id == "unresolved-blockers" {
                json!({
                    "id": "blocker-a-1", "type": "UnresolvedBlocker", "label": "Open SSO question",
                    "status": "inferred", "asOf": null, "citationIds": ["cite-a-1"],
                    "derivation": {"ruleId": "m4.unresolved-dependency", "ruleVersion": "1", "inputIds": ["q-1", "task-1"]},
                })
            } else {
                json!({
                    "id": "req-a-1", "type": "Requirement", "label": "Use MFA", "status": "asserted",
                    "asOf": null, "citationIds": ["cite-a-1"], "derivation": null,
                })
            };
            Some((
                fact,
                json!({
                    "id": "cite-a-1", "sourceId": "note-h-a-src-1",
                    "evidenceText": "Dùng MFA cho mọi tài khoản", "startOffset": 0, "endOffset": 7,
                }),
                "Current requirements: Use MFA.",
            ))
        }
        HANDLE_B if lowered.contains("bravo") => Some((
            json!({
                "id": "req-b-1", "type": "Requirement", "label": "Ship Bravo weekly", "status": "asserted",
                "asOf": null, "citationIds": ["cite-b-1"], "derivation": null,
            }),
            json!({
                "id": "cite-b-1", "sourceId": "note-h-b-src-1",
                "evidenceText": "Ship Bravo weekly", "startOffset": 0, "endOffset": 17,
            }),
            "Current requirements: Ship Bravo weekly.",
        )),
        _ => None,
    };
    let meta = json!({
        "projectionVersion": "m4.v1",
        "sourceRevision": source_revision(handle),
        "asOf": AS_OF,
        "partial": false,
        "stale": false,
    });
    let query = json!({
        "queryVersion": "m4.v1",
        "queryId": query_id,
        "parameters": {"limit": limit},
    });
    match grounded {
        Some((fact, citation, text)) => (
            200,
            json!({
                "answerVersion": "m4.v1",
                "query": query,
                "text": text,
                "facts": [fact],
                "citations": [citation],
                "meta": meta,
                "complete": true,
                "abstained": false,
                "warnings": [],
            }),
        ),
        None => (
            200,
            json!({
                "answerVersion": "m4.v1",
                "query": query,
                "text": "No verified facts were found in this project for the requested question.",
                "facts": [],
                "citations": [],
                "meta": meta,
                "complete": false,
                "abstained": true,
                "warnings": ["no_evidence"],
            }),
        ),
    }
}

pub(crate) fn fake_graph_route(
    method: &str,
    raw_path: &str,
    headers: &HashMap<String, String>,
    body: &Value,
) -> Option<(u16, Value)> {
    let path = raw_path.split('?').next().unwrap_or(raw_path);
    let params = query_params(raw_path);
    if path == "/v1/project-context/answers" {
        if method != "POST" {
            return Some(problem(
                405,
                "METHOD_NOT_ALLOWED",
                "Method not allowed",
                "Only POST is faked.",
            ));
        }
        if let Some(problem) = scoped_problem(headers, None) {
            return Some(problem);
        }
        let handle = headers
            .get("x-projecta-scoped-handle")
            .map(String::as_str)
            .unwrap_or_default();
        let question = body
            .get("question")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let limit = body.get("limit").and_then(Value::as_u64).unwrap_or(50);
        return Some(answer_body(handle, question, limit));
    }
    let rest = path.strip_prefix("/v1/projects/")?;
    let segments: Vec<&str> = rest.split('/').collect();
    // Graph routes only; everything else belongs to the other fakes.
    if segments.get(1) != Some(&"graph") {
        return None;
    }
    let handle = segments[0];
    if method != "GET" {
        return Some(problem(
            405,
            "METHOD_NOT_ALLOWED",
            "Method not allowed",
            "Only GET is faked.",
        ));
    }
    if let Some(problem) = scoped_problem(headers, Some(handle)) {
        return Some(problem);
    }
    match segments.as_slice() {
        [project, "graph"] => {
            let node_limit = query_int(&params, "nodeLimit", 50);
            let edge_limit = query_int(&params, "edgeLimit", 100);
            Some(page(
                project,
                project_nodes(project),
                project_edges(project),
                node_limit,
                edge_limit,
                projection_stale(&params),
            ))
        }
        [project, "graph", "neighborhood", node] => {
            if *node == NODE_DOWN {
                return Some(unavailable());
            }
            let nodes = project_nodes(project);
            if !nodes
                .iter()
                .any(|item| item.get("handle").and_then(Value::as_str) == Some(*node))
            {
                return Some(node_not_found());
            }
            let edges: Vec<Value> = project_edges(project)
                .into_iter()
                .filter(|edge| {
                    edge.get("sourceHandle").and_then(Value::as_str) == Some(*node)
                        || edge.get("targetHandle").and_then(Value::as_str) == Some(*node)
                })
                .collect();
            let mut neighborhood = vec![nodes
                .iter()
                .find(|item| item.get("handle").and_then(Value::as_str) == Some(*node))
                .expect("checked above")
                .clone()];
            for edge in &edges {
                for endpoint in ["sourceHandle", "targetHandle"] {
                    let peer = edge.get(endpoint).and_then(Value::as_str);
                    if peer.is_some_and(|peer| peer != *node)
                        && !neighborhood
                            .iter()
                            .any(|item| item.get("handle").and_then(Value::as_str) == peer)
                    {
                        if let Some(found) = nodes
                            .iter()
                            .find(|item| item.get("handle").and_then(Value::as_str) == peer)
                        {
                            neighborhood.push(found.clone());
                        }
                    }
                }
            }
            let edge_limit = query_int(&params, "edgeLimit", 100);
            Some(page(
                project,
                neighborhood,
                edges,
                50,
                edge_limit,
                projection_stale(&params),
            ))
        }
        [project, "graph", "nodes", node] => node_detail(project, node),
        [project, "graph", "nodes", node, link @ ("evidence" | "lifecycle")] => {
            Some(link_items(project, node, link))
        }
        _ => None,
    }
}
