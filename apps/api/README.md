# Projecta Application API

FastAPI application boundary for the Manual Quick Note slice. It calls the
Semantic Core through finite, typed operations and never accesses Fuseki.

## Local-only API boundary

The supported request contexts are the native per-user `experience` runtime and
the explicitly configured `headless` local mode. `production`, OIDC/session
identity fields, and OpenBao/AppRole configuration are rejected rather than
silently selecting local trust. The API does not expose multi-user login or
session endpoints.

Run checks from this directory:

```text
uv sync --locked --all-groups
uv run pytest
uv run ruff check .
uv run pyright
```

## Native system acceptance

From the repository root, set `PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL` to a
dedicated loopback PostgreSQL maintenance database with permission to create and
drop databases, then run `./scripts/run_sprint10_acceptance.ps1`. The runner
creates and drops only its uniquely named acceptance database; it does not
reuse a developer database or volume. It disables repository `.env` loading and
uses local fixtures and mocked GitHub transport, not live provider credentials.

The native runner also needs PowerShell 7, Java 21/Maven, Node.js/npm, and a
Playwright Chromium installation.

## Native connector recovery

Run `./scripts/run_sprint10_recovery.ps1` from the repository root. The drill
requires native PostgreSQL server and client tools (`initdb`, `pg_ctl`,
`createdb`, `pg_isready`, `psql`, `pg_dump`, and `pg_restore`) on `PATH`; it
starts two disposable clusters bound only to loopback and keeps the source,
destination, backup, and evidence stores under the ignored `.tmp/` directory.
It does not connect to an existing database, use Docker, or consume provider
credentials.

The former production-only Sprint 11 cold-recovery matrix is retired. CI now
checks local encrypted-secret redaction and verifies that refused or failed
backup restores preserve existing local state.
