# Projecta CLI

`projecta` is the Rust console client for the local Projecta runtime. It
attaches to the same per-user supervisor and loopback Application API the
Desktop uses — there is no second backend, no `--url`, and no port override.
Business commands never start the runtime implicitly; only the explicit
`runtime start` command does.

## Commands

```text
projecta --version
projecta --help
projecta runtime status [--format json|text]
projecta runtime start [--format json|text]
projecta runtime stop [--runtime-id <id>] [--format json|text]
projecta project list [--limit <1-100>] [--format json|text]
projecta project show --project <handle> [--catalog-revision <rev>] [--format json|text]
projecta project overview --project <handle> [--catalog-revision <rev>] [--format json|text]
projecta note list --project <handle> [--limit <1-100>] [--format json|text]
projecta note show <note> --project <handle> [--format json|text]
projecta note draft create --project <handle> --input <path|-> [--idempotency-key <k>] [--format json|text]
projecta note draft show <draft> --project <handle> [--format json|text]
projecta note draft update <draft> --project <handle> --input <path|-> [--revision <n>|--if-match <n>|--expected-revision <n>] [--format json|text]
projecta note draft commit <draft> --project <handle> [--idempotency-key <k>] [--format json|text]
projecta note capture --project <handle> --input <path|-> [--idempotency-key <k>] [--format json|text]
projecta note assist --project <handle> --input <path|-> [--format json|text]
projecta review list --project <handle> [--status <pending-review|validated|all>] [--limit <1-100>] [--format json|text]
projecta review show <candidate> --project <handle> [--format json|text]
projecta review validate <candidate> --project <handle> [--format json|text]
projecta review approve <candidate> --project <handle> [--idempotency-key <k>] [--input <path|->] [--format json|text]
projecta review reject <candidate> --project <handle> --reason <text> [--idempotency-key <k>] [--input <path|->] [--format json|text]
projecta review abstain <candidate> --project <handle> [--idempotency-key <k>] [--input <path|->] [--format json|text]
```

- `--format` accepts `json` or `text` (default `text`, human-readable).
  `--json` is a shortcut for `--format json`. Options may appear before or
  after the command words, and `--flag=value` works like `--flag value`.
- `--input <path|->` reads a UTF-8 JSON body from a file, or from stdin when
  the value is `-` (a leading byte-order mark is tolerated). The body is
  validated as JSON before any command runs; malformed input is a usage
  error with no side effects.
- `--project` is the opaque handle returned by `project list`. Scoped
  commands send it, together with the catalog revision, as a request-local
  intent; the server binds that one project to the request. The Desktop's
  stored selection is never read or changed by these commands.
- `--catalog-revision` is the revision the handle was read from. When it is
  omitted, the client resolves the current revision from the catalog first.
  A stale revision is refused by the server before any handler runs.

### Notes

All note commands require `--project` and bind that one project per
request; a note or draft handle from another project is not found there.

- `note list` shows the project's draft handles and committed notes;
  `note show <note>` reads one committed note by the handle `note list`
  or a draft commit returns (`committedNoteHandle`).
- Draft lifecycle: `note draft create` (`--input` body
  `{"title": "…", "items": [{"itemType": "task", "content": "…"}]}`),
  `note draft show <draft>`, `note draft update <draft>` with the
  expected draft revision (`--revision`, `--if-match`, or
  `--expected-revision`; when none is given the current revision is read
  from the draft first, and a stale one is refused with exit code `6`
  before anything is written), and `note draft commit <draft>`, which
  returns the committed draft including its `committedNoteHandle`.
- `note capture` sends a capture DTO
  (`{"title": "…", "rawText": "…", "segments": [{"type": "task",
  "startOffset": 0, "endOffset": 3, "text": "…"}]}`) whose spans are the
  caller's explicit Unicode code-point ranges over the raw text. The
  client never picks quotes or repairs offsets; the server refuses a
  segment whose text does not equal its range, before capturing.
- `note assist` (`--input` body `{"title": "…", "rawText": "…"}`) only
  surfaces the server's proposals or abstention. It saves nothing and
  commits nothing; keep a proposal by separately creating and committing
  a draft from it.
- Writes carry an `Idempotency-Key`: `--idempotency-key` wins, then an
  `idempotencyKey` field in the input, then a fresh per-invocation key.
  Replaying a create, capture, or commit with the same supplied key
  returns the original result instead of a second write.
- `--input` also accepts a wrapped envelope
  `{"apiVersion": 1, "idempotencyKey": "…", "expectedRevision": 1,
  "body": {…}}` (`dto`/`payload` work for `body`); envelope fields are
  consumed by the client and the inner DTO is what reaches the API.
  Invalid JSON is refused with exit code `2` before any request; a DTO
  the server rejects keeps exit code `7` and writes nothing.

### Review

All review commands require `--project` and bind that one project per
request; a candidate handle from another project is not visible there.
The surface is source-first: `review list`, `review show <candidate>`,
and `review validate <candidate>` read the candidate payload, its
source version, and its validation state before any decision is
offered. `review validate` reports `conforms` (with `violations`) and
exits `0` either way, mirroring the desktop validation panel.

Decision commands (`review approve`, `review reject`,
`review abstain`) re-read the source-first detail in the same
invocation and derive the receipt payload from it (candidate
revision, source version, anchor/evidence digest); the client never
invents those digests. An optional `--input` DTO may carry the same
fields plus `reason` (reject) and `idempotencyKey`; a supplied field
that no longer matches the fresh detail is refused as stale with exit
code `6` before anything is written. A stale or quarantined detail
also writes nothing. Writes carry an `Idempotency-Key` exactly like
the note writes: `--idempotency-key` wins, then the input's
`idempotencyKey`, then a fresh per-invocation key. Replaying a
decision with the same supplied key returns the original receipt
(`outcome: "replayed"`, same `receiptId`/`receiptDigest`); a recorded
receipt read back through `review show` survives a runtime restart.

Which desktop action each command mirrors, checked against the
implemented review screen (not endpoint names):

| CLI command | Desktop action it mirrors | Receipt / write |
| --- | --- | --- |
| `review list` | Pending-candidates queue load | Read only |
| `review show <candidate>` | Selecting a candidate (source-first detail load) | Read only |
| `review validate <candidate>` | "Validate selected candidate" (result shown in the panel, success or attention) | Validation run only; no receipt |
| `review approve <candidate>` | "Record manual approval" (manual Note candidates only, shown only after conforming validation) | Approval receipt; `materializationState: "blocked"` — no asserted/inferred write |
| `review reject <candidate>` | "Record rejection receipt" (manual Note candidates, reason required) | Rejection receipt; no asserted/inferred write |
| `review abstain <candidate>` | "Record abstention receipt" / "Abstain" | Abstention receipt; no asserted/inferred write |

Eligibility and guards, following that screen:

- Approval and rejection receipts exist only for manual Note
  candidates. For any other candidate, `review approve` /
  `review reject` refuse explicitly (`REVIEW_APPROVAL_INELIGIBLE` /
  `REVIEW_REJECTION_INELIGIBLE`, exit `7`) and write nothing: the
  desktop "Confirm Requirement" button materializes an assertion
  through a core decision, which this CLI never does, and the desktop
  non-manual reject is a core decision without a receipt. Abstention
  is receipt-backed for both candidate kinds.
- Approval runs validation first and stops (exit `7`,
  `VALIDATION_FAILED`, no receipt) when it does not conform — the
  server also refuses unvalidated manual candidates. A non-manual
  abstention has the same validation gate, matching the desktop
  screen, which only offers non-manual decisions after conforming
  validation. Manual rejection and abstention need no prior
  validation, as on the desktop screen.
- `review reject` requires a non-empty reason (`--reason` or the
  input's `reason` field); a missing reason is a usage error (exit
  `2`) before any request. Malformed `--input` JSON is likewise exit
  `2` with no side effects.
- A second decision under a different idempotency key conflicts with
  the recorded receipt history on the server (exit `6`).

## Scripting contract

- In JSON mode, stdout is exactly one compact JSON document (UTF-8, no BOM)
  on success and on failure:

  ```json
  {"schemaVersion":1,"command":"project list","ok":true,"result":{...},"requestId":"...","operationId":"..."}
  {"schemaVersion":1,"command":"project list","ok":false,"error":{"code":"...","message":"...","exitCode":3},"requestId":null,"operationId":null}
  ```

- Diagnostics never enter stdout. In JSON mode stderr stays empty; in text
  mode a failure is one line on stderr and stdout stays empty.
- Exit codes (`$LASTEXITCODE`): `0` success; `2` usage/input; `3`
  runtime stopped, not ready, or interrupted; `4` runtime
  lock/port/ownership/identity conflict; `5` access or unsafe scope; `6`
  stale revision or idempotency conflict; `7` domain
  validation/not-found/unsupported; `8` unexpected I/O, API, or runtime
  failure. The API's own error code travels inside the JSON error object,
  alongside `requestId`/`operationId` correlation when the server sent any.
- PowerShell 7 is the supported scripting shell. Vietnamese and other
  non-ASCII names, file paths, and JSON bodies pass through as UTF-8.

Example:

```powershell
$catalogJson = projecta project list --json
if ($LASTEXITCODE -ne 0) { throw "catalog failed: $catalogJson" }
$catalog = $catalogJson | ConvertFrom-Json
$project = ($catalog.result.projects | Where-Object name -eq 'Fixture A').handle
projecta project overview --project $project --json | ConvertFrom-Json
```

## Runtime discovery

The client resolves the data root from `PROJECTA_LAUNCHER_DATA_ROOT` or
`%LOCALAPPDATA%\Projecta`, and the package root from
`PROJECTA_DESKTOP_PACKAGE_ROOT` / `PROJECTA_LAUNCHER_PACKAGE_ROOT`, from a
packaged `ProjectaLocal.exe` beside the executable, or from a source
checkout ancestor holding `scripts/projecta_local.py`.

A runtime is trusted only when the per-user lock is held, the published
`state/runtime.json` binds this exact data root (and package root when one
is resolved) at the expected control protocol and package version, the
manager PID is alive with the published creation time (and the packaged
image for a packaged supervisor), and—when the runtime reports ready—the
loopback readiness document carries the same runtime ID. When stopped,
business commands fail with `RUNTIME_STOPPED` and exit code `3` plus
guidance to run `projecta runtime start`.

`runtime start` spawns the existing supervisor detached (no window, no
inherited streams), then waits for the verified ready state; a concurrent
second start attaches to the same tree. `runtime stop` publishes one
identity-bound stop request for the exact verified runtime ID and waits
for the stopped state. Short commands exiting (or Ctrl+C) never stop a
runtime they did not start.

## Building

```powershell
cargo build --release --manifest-path apps/cli/Cargo.toml
cargo test --manifest-path apps/cli/Cargo.toml
cargo clippy --manifest-path apps/cli/Cargo.toml --all-targets -- -D warnings
```

The binary is `projecta` (`projecta.exe` on Windows). Shipping it beside
the Desktop and wiring the per-user install/PATH entry is a separate
packaging step; this crate is the console entry itself.
