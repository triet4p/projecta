$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
& uv run --project (Join-Path $root "apps/api") pytest -q `
    (Join-Path $root "apps/api/tests/test_main.py") -k "readiness or live_health"
if ($LASTEXITCODE -ne 0) {
    throw "Native API liveness/readiness tests failed with exit code $LASTEXITCODE."
}

Write-Output "Native API liveness and readiness contract verified."
