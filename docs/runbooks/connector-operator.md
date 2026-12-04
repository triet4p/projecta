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

## Java 25 package upgrade and recovery

The published `v1.0.0` package uses Java 21. The unreleased `1.0.1` candidate
uses Temurin JRE `25.0.5.1+2` and accepts only the exact source manifest
SHA-256 `35823edee18b01d557621df60800dc4d4b66588f4a5328df66e576ac7e83834a`
and source tuple: app `1.0.0`, data contract `1`, Python `3.12.10`, Java
`21.0.12.1+1`, Fuseki `6.2.0`, and PostgreSQL `16.15`. The old Ed25519
fingerprint is
`610eecc9ac2a2f90cd4dccb496e43c31178610dadcde39a6e0ebaa9902fa9925`.
The candidate target tuple is app `1.0.1`, data contract `1`, Python `3.12.10`,
Java `25.0.5.1+2`, Fuseki `6.2.0`, and PostgreSQL `16.15`; the replacement
Ed25519 fingerprint is
`f9dc3d8feca3a3334c1c02f8938daecfa13e755b4525ca07d27eb679456a83a2`.

Before running setup, obtain the installer through the owner-approved path and
compare its SHA-256 with its build receipt. Run it interactively as the same
Windows user. The consent dialog binds both fingerprints and tuples, source
manifest hash, and candidate manifest hash; `/S` silent setup is refused. The
installer and Windows binaries are Authenticode `NotSigned`, so Windows cannot
verify their publisher and SmartScreen or antivirus software may warn. The
v1.0.0 launcher remains unchanged and rejects the new identity as an ordinary
signed update. Do not use its update command for this transition.

The installer verifies the old package with the old key and the signed
candidate with the replacement key. It requires the runtime stopped, creates
the pre-upgrade snapshot with the old supervisor as the same user, verifies
the snapshot and the complete state before atomically committing the
installation record. The snapshot covers configuration, PostgreSQL,
Fuseki/TDB2, SQLite, evidence, receipts, setup registries, and DPAPI-protected
secrets. The data contract remains `1`; no schema downgrade or ciphertext
transfer between users occurs.

If setup fails before commit, the `v1.0.0` installation record and data remain
authoritative; retain any verified snapshot and retry the owner-approved
installer after resolving the failure. Do not start the candidate against the
old tuple.

After commit, never start `v1.0.0` against candidate data. To recover, stop
Projecta and use the candidate supervisor's explicit restore command with the
recorded pre-upgrade backup ID. The candidate verifies the installed signed
v1.0.0 package, the committed migration record, and the exact snapshot hash
before atomically restoring all old state and the old installation record:

```powershell
$candidate = Join-Path $env:LOCALAPPDATA 'Programs\Projecta\1.0.1\ProjectaLocal.exe'
$old = Join-Path $env:LOCALAPPDATA 'Programs\Projecta\1.0.0\ProjectaLocal.exe'
$backupId = Read-Host 'Pre-upgrade backup ID'
& $candidate backup restore $backupId --confirm
& $old status
& $old start
```

If the candidate supervisor is damaged, reinstall the same hash-verified
candidate installer interactively before recovery. A v1.0.0 snapshot is
restorable only through the exact committed migration record; other
cross-version or cross-user restores remain refused. Candidate backups restore
only with the exact candidate application, runtime, and data-contract tuple.
Do not copy mutable stores or DPAPI ciphertext between Windows users.

## Failure and retry

Database, evidence, or Semantic Core failures and malformed adapter output
must produce a correlated safe terminal state. Do not enable automatic retries.
Preserve the failed run and dead letter for review; retry only after checking
the dependency and connector revision. Reset only an isolated local fixture
environment through its documented native migration path.
