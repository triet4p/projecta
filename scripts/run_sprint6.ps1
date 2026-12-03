$ErrorActionPreference = "Stop"
& .\scripts\run_native_semantic_tests.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
uv run --project apps/api python evaluation/sprint-6/run_offline.py
uv run --project apps/api ruff check apps/api/src apps/api/tests evaluation/sprint-6
uv run --project apps/api pyright apps/api/src/projecta_api/retrieval apps/api/src/projecta_api/routes.py
uv run --project apps/api pytest -q apps/api/tests
& .\scripts\run_native_system_tests.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
git diff --check
