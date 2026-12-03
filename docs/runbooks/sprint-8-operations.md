# Sprint 8 Operations — Local Runtime Health and Failure Diagnostics

> This file now describes the current native per-user Desktop runtime. Compose
> profiles, container health, and production bootstrap procedures below were
> removed; their sprint records and historical deployment documents remain.

## Truthful health states

- `/health/live` means the local API process is answering.
- `/health/ready` means the API's declared dependency and configuration contract is usable.
- The Desktop management surface displays the eight startup observations; an
  unavailable or not-ready service remains a failure, never a synthetic success.

## Inspect exact probe evidence

Use the same-window management or Diagnostics surface first. While Projecta is
running, check the API from PowerShell:

```powershell
Invoke-WebRequest http://127.0.0.1:18732/health/live
Invoke-WebRequest http://127.0.0.1:18732/health/ready
```

Record response status and safe readiness fields. Do not replace a failed
readiness result with a successful UI page load or a manual restart.
Local service logs remain under the per-user data root; do not share them
without reviewing for sensitive content.

## Check boundaries in order

In the Desktop management surface, inspect the observed startup chain:
PostgreSQL, Fuseki, Semantic Core, API, then core and session readiness. If a
service is not ready, start with the first failing dependency and its finite
diagnostic code. Use the loopback checks above only after capturing the
Desktop's status.

A `503` readiness result is an explicit dependency/configuration failure. It is
not permission to restart blindly, change provider, or use a fallback project.

## Required failure evidence

When a service is not ready, record:

1. The failing startup step or service and its observed status.
2. The loopback health command, HTTP status, and safe readiness fields.
3. The correlated `requestId`/`operationId` and finite diagnostic/problem code.
4. The first failed dependency in the chain: PostgreSQL, Fuseki, Semantic Core,
   API configuration, or a requested provider operation.

Never paste secrets, provider payloads, prompts, raw Note text, SPARQL, RDF,
graph IRIs, or stack traces into an incident record.

## First run and project selection

Install the per-user Windows package and open Projecta from its shortcut. On a
fresh data root, create the workspace in the same Desktop window; on an
existing workspace, opening Projecta starts its owned runtime automatically.
No Compose profile, production environment variables, or manual project/actor
headers are part of this workflow.

Select the visible project in the application. The server owns the actor and
selection context and returns opaque handles; do not send raw project IDs,
trusted-context headers, or fall back to another project after a stale
selection. Use Change project to clear and select again.

## Structured Note workflow

In the selected workspace, open Notes or New Note:

1. Add ordered typed NoteItems and source content; duplicate content is valid
   and remains distinct by position.
2. Save draft. Empty drafts are allowed while editing; the server derives
   canonical `rawText` and Unicode code-point offsets.
3. Use assisted import only to load editable proposals. Import never commits
   automatically; an explicit abstention is a successful visible outcome.
4. Commit only after the draft is non-empty and ready. The source Note remains
   evidence; candidate review and asserted knowledge are separate lifecycle
   boundaries.

The public boundary is documented in
`docs/architecture/structured-note-api.md`. The browser uses
`/v1/projects/{handle}/notes/drafts`, `/notes/import`, `/notes`, and the
draft commit endpoint; opaque handles are display/navigation tokens, not user
input fields.

## Graph and review operations

Graph is a bounded projection, not an RDF browser. Use finite filters, the
accessible companion table, and one-hop expansion. Each node exposes label,
semantic type, lifecycle, verification, provenance, evidence count, freshness,
and available actions. Empty, stale, partial, and unavailable states are
distinct; never infer a failed query from an empty table.

Review Queue lists labeled candidate handles without asking the operator to
type one. Select a candidate, validate it, optionally save an audited
structured correction, then explicitly confirm or reject. Revalidation is
required after correction. Evidence and history traversal must remain inside
the selected project scope.

Q&A accepts a bounded natural-language question and returns answer completeness,
warnings, facts, and citations. It does not accept SPARQL or arbitrary graph
filters. A partial/abstained answer is not the same as a transport failure.

## Errors, correlation, retry, and recovery

Every response carries `X-Request-Id`; mutation requests also carry an
operation/idempotency boundary. Public errors are finite
`application/problem+json` contracts with `code`, safe `detail`, and the
correlation ID. Record the service, route class, timestamp, request ID,
operation ID, HTTP status, and problem code—not payloads or secrets.

Use one explicit retry after checking the correlated failure and current
readiness. Do not retry a mutation by refreshing, changing provider, switching
project, or submitting a new idempotency key. Resolve stale revisions by
reloading the selected project/draft and asking the operator to review the
new state. Resolve a not-ready service from the first failing dependency in
the health chain, then rerun the original user action explicitly.

| Problem state | Operator action | Prohibited fallback |
| --- | --- | --- |
| `PROJECT_SELECTION_REQUIRED` or stale selection | Return to Projects and select again | Local/default project |
| `NOTE_DRAFT_CONFLICT` | Reload the draft and reconcile visible revisions | Silent overwrite |
| `CANDIDATE_EDIT_CONFLICT` | Reload candidate and reapply an intentional correction | Blind retry |
| `SEMANTIC_CONTRACT_UNAVAILABLE` | Inspect readiness and correlated dependency logs | Empty graph/queue or provider switch |
| explicit import abstention | Review the reason and edit manually if desired | Auto-commit or raw Note fallback |

Failed writes must leave no partial semantic mutation. Restart only after
capturing health evidence; a restart is not a substitute for diagnosis.

## Operator commands and safe evidence

Use the Desktop management/Diagnostics surfaces and the loopback health checks
above. When reporting a failure, include only the step/service, HTTP status,
finite diagnostic or problem code, timestamp, and request/operation ID.

For a full local data backup or restore, stop the runtime and use the bundled
supervisor commands in the
[native Desktop runbook](sprint-7-local-experience.md). They are not a
replacement for project export/import and are not the planned Rust `projecta`
business CLI.

Related contracts: [Application API](../architecture/application-api.md),
[Project context selection](../architecture/project-context-selection.md),
[Graph projection API](../architecture/graph-projection-api.md),
[Correlated logging](../architecture/correlated-logging.md), and
[fail-explicit runtime contract](../architecture/fail-explicit-runtime-contract.md).
