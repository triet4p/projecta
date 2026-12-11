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
