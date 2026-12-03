# Connector Operator Runbook — Native Local Runtime

## Deployment boundary

The supported runtime is one native Windows Desktop installation per Windows
user. `ProjectaLocal.exe` owns PostgreSQL, Fuseki/TDB2, Semantic Core, and the
Application API on loopback; connector rows use the local PostgreSQL store and
raw bytes use the per-user Evidence Store. There is no separate connector
database service, Compose volume, OpenBao integration, or production identity
path in the current product.

Connector authorization is server-owned and project-scoped. Enable only an
explicitly supported connector for the selected local project. A local
connector run is not evidence of a remote production identity or tenant boundary.

## Diagnostics

Correlate the request ID/operation ID with the connector start and terminal
telemetry event. Expect one start and one terminal event per run attempt. Safe
telemetry contains connector type, hashed project scope, outcome, duration,
bounded event/replay counts, and no credentials, payloads, RDF, SQL, paths, or
internal resource identifiers. Audit rows cover installation lifecycle, run,
retry, and terminal outcome.

## Backup and restore

For normal user recovery, close the Desktop and create a full per-user snapshot
with the packaged supervisor from its installation directory:

```powershell
.\ProjectaLocal.exe backup create
$backupId = Read-Host 'Backup ID'
.\ProjectaLocal.exe backup restore $backupId --confirm
```

The runtime must be stopped. The snapshot includes connector PostgreSQL state
and evidence with the rest of the local installation; restore retains the
pre-restore state. Review the backup ID before confirming a restore. Do not
copy live data directories or restore over an active runtime.

`scripts/connector_backup.py` and `scripts/connector_recovery_drill.py` are
low-level native source/validation tools, not the installed product backup
workflow. They require native PostgreSQL client tools, explicitly supplied
process environment, a quiesced connector boundary, and an isolated restore
target. Never aim them at a shared or production database.

## Failure and retry

Database, evidence, or Semantic Core failures and malformed adapter output
must produce a correlated safe terminal state. Do not enable automatic retries.
Preserve the failed run and dead letter for review; retry only after checking
the dependency and connector revision. Reset only an isolated local fixture
environment through its documented native migration path.
