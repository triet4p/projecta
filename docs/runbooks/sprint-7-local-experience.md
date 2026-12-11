# Native Windows Desktop and Local Runtime Runbook

> This is the current per-user setup and operations guide. The Sprint 7 Compose
> workflow and Sprint 11 production identity procedures are retired; see the
> [historical deployment record](../initialization/08-Deployment-Choice.md) and
> [historical identity contracts](../architecture/production-identity-contract.md).

## Supported boundary

Projecta runs as a native Windows per-user Desktop. Its bundled supervisor owns
the API, Semantic Core, PostgreSQL, and Fuseki/TDB2 processes on loopback. The
current runtime has no Docker/Compose, OIDC sign-in, multi-user server, or
remote backend.

The supported Windows package includes its pinned runtime. It does not require
developer Java, Python, Node, `uv`, or Docker. The installer checks the
WebView2 Evergreen and Visual C++ prerequisites and offers their vendor
installers with explicit consent when needed.

## Install and first run

1. Install the current per-user Windows package from the
   [Projecta GitHub Releases](https://github.com/triet4p/projecta/releases).
2. Open Projecta from its installed shortcut. Opening an existing workspace
   starts its owned runtime automatically; a fresh data root shows the
   workspace-creation card in the same window.
3. Follow the observed startup steps in the management surface. It reports the
   package, supervisor, PostgreSQL, Fuseki, Semantic Core, API, core readiness,
   and session readiness states; it does not simulate progress.
4. On a terminal failure, capture the finite diagnostic code and first failed
   step before choosing the single user-initiated recovery action.

The bundled React SPA runs in the Tauri WebView2 against the owned loopback API.
The `projecta` Rust business CLI is planned but not shipped; `ProjectaLocal.exe`
is the internal runtime supervisor, not that CLI.

## Settings and external calls

Manual capture, review, and local project workflows do not require an LLM
provider. Configure a provider in Settings only when authorized and request
assistance explicitly. Local credentials remain in the per-user encrypted
secret store; never copy them into `.env`, browser storage, logs, or support
tickets. Enabling an external connector or provider can contact that service;
local-only describes Projecta's runtime and data ownership, not guaranteed
offline operation.

## Health and diagnostics

Prefer the Desktop management and Diagnostics surfaces. While the owned runtime
is running, these safe loopback checks can distinguish API liveness from
dependency readiness:

```powershell
Invoke-WebRequest http://127.0.0.1:18732/health/live
Invoke-WebRequest http://127.0.0.1:18732/health/ready
```

Record the status code, failing service/step, finite diagnostic code, and
request/operation ID. Do not paste secrets, raw Notes, provider payloads,
database files, RDF, or filesystem paths into an incident record. Do not restart
blindly or switch project/provider to hide a readiness failure.

## Shared supervisor ownership and attachment

The desktop may attach only after the existing per-user supervisor identity
matches the canonical install/data roots, protocol and package version, live
manager process and creation time, packaged image, and (when ready) API
`runtimeId`. A stale status file is not evidence of a running runtime. A held
lock with an unverifiable or incompatible identity fails closed; do not remove
the lock or start a second process tree to recover.

The bundled supervisor's `status` command performs discovery only and never
starts Projecta. In the unreleased `1.0.1` candidate, `start --detach` is an
explicit supervisor operation that starts or attaches to the same runtime and
returns after verified readiness. It does not launch the Desktop or browser.
The Rust `projecta` business CLI remains planned and unavailable; business
commands must not implicitly start the runtime. Closing a window attached to a
runtime only detaches it; only an explicit identity-bound Stop request asks the
shared supervisor to shut down its own services. A single missed readiness
probe is not treated as that stop: the desktop re-confirms the verified
identity over a bounded window before it presents loss or degradation.
The supervisor applies the same rule to its own service probes: a live service
that misses one probe does not shut the tree down; only repeated consecutive
misses do. Every process the supervisor spawns, including setup tasks and
readiness probes, is created without a console window.

## Full installation backup and restore

Close Projecta first so its owned runtime is stopped. From the installed package
directory, the bundled supervisor can inspect status and create a full local
snapshot:

```powershell
.\ProjectaLocal.exe status
.\ProjectaLocal.exe backup create
```

Backups are stored under `%LOCALAPPDATA%\Projecta\backups`. Review and preserve
the exact backup ID before any restore. Restore only while the runtime is
stopped; the supervisor retains the pre-restore state:

```powershell
$backupId = Read-Host 'Backup ID'
.\ProjectaLocal.exe backup restore $backupId --confirm
```

These are packaged supervisor commands, not the planned Rust business CLI. Do
not copy live PostgreSQL, Fuseki, SQLite, or evidence directories by hand.

## Source setup and validation

For local source work only, `.\scripts\setup-local-env.ps1` copies the tracked
`.env.example` into the ignored `.env` and generates local settings without
printing credentials. The packaged Desktop does not use this file. Follow the
[Tech Stack](../initialization/06-Tech-Stack.md) and repository
[validation guidance](../../AGENTS.md) for native source checks; no Compose
acceptance wrapper remains.
