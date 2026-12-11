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
projecta project export --project <handle> --output <zip> --confirm [--format json|text]
projecta project import preview --input <zip|-> [--format json|text]
projecta project import apply <token> --confirm [--format json|text]
projecta project import status <token> [--format json|text]
projecta project import cancel <token> [--format json|text]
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
projecta graph list --project <handle> [--node-limit <1-100>] [--edge-limit <1-200>] [--projection-revision <rev>] [--format json|text]
projecta graph show [<node>] --project <handle> [--format json|text]
projecta graph neighbors <node> --project <handle> [--edge-limit <1-100>] [--depth 1] [--format json|text]
projecta graph evidence <node> --project <handle> [--format json|text]
projecta graph lifecycle <node> --project <handle> [--format json|text]
projecta qa ask [--question <text>|<question text>] --project <handle> [--limit <1-100>] [--input <path|->] [--format json|text]
projecta connector catalog [--format json|text]
projecta connector list --project <handle> [--limit <1-100>] [--offset <0-10000>] [--format json|text]
projecta connector show <installation> --project <handle> [--format json|text]
projecta connector create --project <handle> --input <path|-> [--format json|text]
projecta connector update <installation> --project <handle> [--input <path|->] [--expected-revision <n>] [--format json|text]
projecta connector enable <installation> --project <handle> [--expected-revision <n>] [--format json|text]
projecta connector disable <installation> --project <handle> [--expected-revision <n>] [--format json|text]
projecta connector delete <installation> --project <handle> [--format json|text]
projecta connector sync <installation> --project <handle> [--expected-revision <n>] [--idempotency-key <k>] [--format json|text]
projecta connector run list <installation> --project <handle> [--limit <1-100>] [--format json|text]
projecta connector run show <installation> <run> --project <handle> [--format json|text]
projecta connector run retry <installation> <run> --project <handle> [--expected-revision <n>] [--run-revision <n>] [--format json|text]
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

### Graph and questions

All graph and question commands require `--project` and bind that one
project per request, exactly like the note and review commands; a node
handle from another project is not visible there, and the Desktop's
stored selection is never read or changed. `graph list` (and a bare
`graph show`) reads the finite server projection with explicit page
limits (`--node-limit` 1-100, default 50; `--edge-limit` 1-200,
default 100; `--limit` aliases the node limit). `graph show <node>`
reads one node's detail, relations, evidence, and lifecycle summaries.
`graph neighbors <node>` returns one finite hop around the node;
`--depth` accepts only `1`, because the server projection is bounded
one hop and this client never traverses further or rebuilds inference
implicitly. `--projection-revision <r>` pins a graph read to one
projection revision. `graph evidence <node>` and
`graph lifecycle <node>` read the node's evidence and lifecycle items.

Every result cites its binding: the project handle, the catalog
revision the handle was resolved against (`catalogRevision` and the
`scope` object), and the server's own `sourceRevision` /
`materializationRevision` where the projection carries them.

The outcomes are distinct and never conflated:

- An empty projection (no visible nodes) and an empty evidence or
  lifecycle list are successful reads with `state: "empty"` (exit `0`),
  not errors.
- A stale projection (`stale: true`, a stale node link, or a stale
  catalog revision) is refused with exit `6`
  (`GRAPH_PROJECTION_STALE` or `PROJECT_SCOPE_STALE`); the stale body is
  never presented as current.
- An unavailable Semantic Core surfaces the server's `503`
  (`SEMANTIC_CONTRACT_UNAVAILABLE`) with exit `8`.
- A node that is not visible in the bound project is exit `7`
  (`RESOURCE_NOT_FOUND`), distinct from the empty outcomes above.

`qa ask` (alias `ask`) sends one grounded question to the bound
project: the question may be positional text, `--question <text>`, or
a `question` field (with optional `limit` 1-100, default 50) in an
`--input` JSON DTO; supplying it in more than one conflicting way is a
usage error. The request is read-only and the client makes no model
call itself. A grounded answer carries its facts and citations
(`facts[].citationIds` always resolve into `citations[]`, each with
`sourceId`, `evidenceText`, and offsets) plus `meta.sourceRevision`.
An answer with no verified facts is an abstention: exit `0` with
`state: "abstained"`, `abstained: true`, empty citations, and the
server's `no_evidence` warning — again distinct from stale (exit `6`,
`STALE_PROJECTION`) and from an unavailable core (exit `8`). An answer
that states facts without resolving citations is refused (exit `7`,
`ANSWER_WITHOUT_EVIDENCE`) instead of being relayed as grounded.
Malformed `--input` JSON is exit `2` before any request is made.

### Connectors

`connector catalog` reads the connector catalog (no project needed).
Every installation and run command requires `--project` and binds that
one project per request; an installation handle from another project
is not found there, and the Desktop's stored selection is never read
or changed. Results cite the binding (`projectHandle`,
`catalogRevision`, and the `scope` object).

Lifecycle commands mirror the Desktop configuration screen:

- `connector create` sends non-secret configuration only
  (`--input` body `{"connectorType": "json-mock",
  "fixtureReference": "…", "capabilities": ["inbound-import"]}`, or the
  `--connector-type`/`--fixture-reference`/`--teams-setup-handle`/
  `--github-setup-handle`/`--capability` flags). A Teams or GitHub
  Public Issues installation binds an operator setup handle — a
  reference the server resolves, never a token entered here.
- `connector update <installation>` patches the fixture reference,
  capabilities, or setup handle. It requires the expected installation
  revision (`--expected-revision`/`--revision`/`--if-match`, an
  `expectedRevision` input field, or the current revision read back
  when none is supplied); a stale revision is refused before anything
  is written.
- `connector enable <installation>` and `connector disable
  <installation>` toggle the installation with the same expected
  revision rule.
- `connector delete <installation>` refuses explicitly
  (`CONNECTOR_DELETE_UNSUPPORTED`, exit `7`): the local API offers no
  installation deletion, so disabling is the supported retirement.

Runs:

- `connector sync <installation>` (alias: `connector run
  <installation>`) starts a run for the installation
  and reports it only at a terminal state. The accepted response is
  never presented as completion: a run still reporting `running` is
  polled until it settles. Terminal success states (`succeeded`,
  `empty`, `replayed`, `truncated`) exit `0`; a terminal failure
  (`failed`, `cancelled`, `unavailable`) refuses with exit `7`
  (`CONNECTOR_RUN_FAILED`) naming the safe failure code. Syncing a
  disabled installation refuses before anything runs
  (`CONNECTOR_DISABLED`, exit `6`).
- `connector run list <installation>`, `connector run show
  <installation> <run>` (aliases: `status`, `read`), and
  `connector run retry <installation> <run>` read and retry runs of
  that one installation. Retry follows the server policy: only a
  failed parent run can be retried, at its expected run revision
  (`--run-revision`/`--expected-run-revision`, or the current run
  revision read back). The retried run is likewise reported only at
  its terminal state.

Guards and secrets:

- Every write is fenced by the expected installation revision and,
  for `connector sync`, an `Idempotency-Key` (`--idempotency-key`, an
  `idempotencyKey` input field, or a fresh per-invocation key).
  Replaying a sync with the same supplied key returns the original
  run as `replayed` instead of a second run. The create and retry
  routes accept no client idempotency key on the server, so this
  client does not present one as honoured there.
- Secret-like input fields (`token`, `password`, `apiKey`,
  `credentials`, and similar) are refused with exit `2` before any
  request, malformed `--input` JSON likewise, and unknown input
  fields write nothing. Responses are stripped of secret-like members
  before either output mode renders them; operator setup handles are
  forwarded to the API but never echoed back.
- A forbidden action (for example creating an installation while the
  local connector admin capability is off) surfaces the server's
  `CONNECTOR_FORBIDDEN` with exit `5`; a handle from another project
  is exit `7` (`CONNECTOR_NOT_FOUND`), never a leak of the other
  project's installation.

### Project transfer

`project export` moves one project into a portable archive file, and
the `project import` commands move such an archive into this
installation. The two directions are deliberately asymmetric in scope:
export is bound to one project (`--project`, like every other scoped
command), while import is top-level because the destination project
does not exist yet — the archive's own identity, shown at preview, is
what will be created. `--project` is therefore not accepted on import
commands.

- `project export --project <handle> --output <zip> --confirm` asks the
  server for the portable archive and streams it to a temporary sibling
  file, then verifies the downloaded size and SHA-256 against the
  digests the server reported in its response headers before renaming
  it into place. A truncated or altered download is discarded, never
  kept; an `--output` path that already exists is refused before any
  request, so an earlier archive is never overwritten. The result
  carries `sizeBytes`, `sha256`, and `verified: true`. `--confirm` is
  required (there is no interactive prompt): it is the explicit
  authorization to create a plaintext archive of the project's data.
- `project import preview --input <zip|->` uploads the archive for
  server-side validation without changing anything: the preview
  reports the project identity, record counts, the destination action
  (`add-project` or `already-imported`), size, SHA-256, and the
  plaintext warning. The client hashes the local file first and
  refuses to present a preview whose server-side digest does not match
  the bytes sent. Unlike the other commands' JSON `--input`, this one
  reads raw archive bytes (from the file, or stdin when `-`).
- `project import apply <token> --confirm` applies a previewed archive.
  Without `--confirm` nothing is sent and the preview stays usable.
  The server fences the apply under its maintenance epoch and either
  imports the project live (`alreadyImported: false`,
  `restartRequired: false`) or, when the same archive was already
  imported, reports `alreadyImported: true` without creating a second
  copy. Applying a token consumes it.
- `project import status <token>` reads the durable import result
  (`complete` or `failed` with its failure code). A token whose
  preview is still pending has no result yet and is reported as
  `IMPORT_NOT_FOUND` (exit `7`), exactly like an unknown or cancelled
  token — pending, applied, and absent are never conflated into a
  guessed state.
- `project import cancel <token>` discards a pending preview and its
  staged archive; applying a cancelled token afterwards is
  `IMPORT_NOT_FOUND`.

Guards and limits:

- Archives are plaintext: integrity hashes detect alteration but are
  not encryption or a signature. Choose the destination and transport
  accordingly; the preview's plaintext warning is relayed verbatim.
- Corrupt, truncated, or otherwise invalid archives are refused at
  preview (`IMPORT_PACKAGE_INVALID`, exit `7`) before any destination
  state changes. A preview token belonging to another actor is
  invisible (`IMPORT_NOT_FOUND`); applying under a different actor is
  refused by the server (`IMPORT_UNAUTHORIZED`, exit `5`).
- The complete-archive size cap of the portable contract (2 GiB) is
  enforced client-side before upload; anything larger is refused
  without sending a byte. Export downloads stream to disk, and file
  uploads stream from disk, so archive size does not translate into
  memory use. The stdin preview form is buffered under the same cap.
- No credentials, tokens, or archive bytes are ever written to stdout:
  JSON mode carries the metadata envelope, text mode the same fields
  as lines, and the archive itself only ever touches the `--output`
  file (export) or the wire (preview).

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
`PROJECTA_DESKTOP_PACKAGE_ROOT` / `PROJECTA_LAUNCHER_PACKAGE_ROOT`, from
the installer-written `active-package.json` pointer beside the installed
stable CLI (trusted only when its client version matches and the package
manifest digest still verifies), from a packaged `ProjectaLocal.exe`
beside the executable or in its parent package directory, or from a
source checkout ancestor holding `scripts/projecta_local.py`. It never
searches the current directory or PATH for a package.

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

The binary is `projecta` (`projecta.exe` on Windows). The native package
build stages this release binary as the manifested `cli/projecta.exe`;
the per-user installer copies it to the stable
`%LOCALAPPDATA%\Programs\Projecta\cli` directory, adds only that
directory (once) to the user PATH, and writes the active-package pointer
there. Desktop (`Projecta.exe`) and the supervisor (`ProjectaLocal.exe`)
stay in the version directory off PATH, so Windows case-insensitivity
can never route `projecta` to the Desktop binary.
