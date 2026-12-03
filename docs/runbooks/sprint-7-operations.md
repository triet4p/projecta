# Sprint 7 Operator and User Notes

> Current operations use the native per-user Windows Desktop. These notes
> replace the retired Compose acceptance commands; the historical Sprint 7/11
> plans and contracts remain unchanged.

## Supported capability truth

The current Desktop exposes the local project workflows and redacted settings.
Candidate confirmation remains governed by the released workflow; a review
receipt does not imply that a Requirement was materialized in Graph.

Settings reads return provider metadata, revision, health, and boolean
credential status. They never return the credential, secret reference, graph
identifier, storage URL, or provider response body.

## Safe checks

Use the Desktop management and Diagnostics surfaces. While the owned runtime is
running, check the local API with:

```powershell
Invoke-WebRequest http://127.0.0.1:18732/health/live
Invoke-WebRequest http://127.0.0.1:18732/health/ready
```

Share only the request ID and finite problem code with an operator. Do not paste
provider keys, full request payloads, database files, or Note text into tickets.

## Source validation

The former `run_sprint7_validation.ps1` and Compose acceptance wrapper are not
current commands. Repository maintainers can use
`.\scripts\run_native_system_tests.ps1` from a PowerShell 7 session with its
documented native tools and a disposable loopback PostgreSQL maintenance URL;
it does not use Compose. See [AGENTS.md](../../AGENTS.md) for scope and setup.
