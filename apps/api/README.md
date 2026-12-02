# Projecta Application API

FastAPI application boundary for the Manual Quick Note slice. It calls the
Semantic Core through finite, typed operations and never accesses Fuseki.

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
