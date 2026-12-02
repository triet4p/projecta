param(
    [switch]$AllowDirtyWorktree,
    [string]$EvidencePath = "docs/sprint-plans/sprint-10/artifacts/s10-61-validation.json"
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$apiRoot = (Resolve-Path (Join-Path $root "apps/api")).Path
$webRoot = (Resolve-Path (Join-Path $root "apps/web")).Path
$evidenceFile = Join-Path $root $EvidencePath
$results = [System.Collections.Generic.List[object]]::new()
$startedAt = [DateTime]::UtcNow

function Invoke-Gate {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string[]]$Arguments = @(),
        [string]$WorkingDirectory = $root
    )
    $commandText = "$FilePath $($Arguments -join ' ')"
    Write-Host "==> $Name"
    $gateStart = [DateTime]::UtcNow
    Push-Location $WorkingDirectory
    $previousErrorActionPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = "Continue"
        $output = @(& $FilePath @Arguments 2>&1 | ForEach-Object { [string]$_ })
        $exitCode = if ($null -eq $LASTEXITCODE) { 0 } else { [int]$LASTEXITCODE }
    } finally {
        $ErrorActionPreference = $previousErrorActionPreference
        Pop-Location
    }
    $results.Add([pscustomobject]@{
        name = $Name
        command = $commandText
        startedAt = $gateStart.ToString("o")
        finishedAt = [DateTime]::UtcNow.ToString("o")
        exitCode = $exitCode
        output = ($output | Select-Object -Last 200)
    })
    $output | Select-Object -Last 20 | ForEach-Object { Write-Host $_ }
    if ($exitCode -ne 0) {
        throw "$Name failed with exit code $exitCode."
    }
}

function Write-Evidence([string]$Status, [string]$Failure = $null) {
    $parent = Split-Path -Parent $evidenceFile
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
    [pscustomobject]@{
        schemaVersion = "s10.validation.v1"
        status = $Status
        startedAt = $startedAt.ToString("o")
        finishedAt = [DateTime]::UtcNow.ToString("o")
        worktreeWasClean = $worktreeWasClean
        allowDirtyWorktree = [bool]$AllowDirtyWorktree
        failure = $Failure
        gates = @($results)
    } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $evidenceFile -Encoding utf8
}

$worktreeWasClean = $false
try {
    Push-Location $root
    try {
        $statusLines = @(git status --porcelain)
        $worktreeWasClean = $statusLines.Count -eq 0
        if (-not $worktreeWasClean -and -not $AllowDirtyWorktree) {
            throw "Validation requires a clean checkout. Re-run on the reviewed checkout or explicitly use -AllowDirtyWorktree for diagnostic evidence."
        }

        Invoke-Gate "Release-contract unit tests" "uv" @(
            "run", "--project", "apps/api", "--with", "jsonschema", "python", "-m", "unittest", "discover", "-s", "scripts/tests", "-p", "test_*.py"
        )
        Invoke-Gate "API Ruff" "uv" @("run", "ruff", "check", ".") $apiRoot
        Invoke-Gate "API Pyright" "uv" @("run", "pyright") $apiRoot
        Invoke-Gate "API full tests" "uv" @("run", "pytest", "-q") $apiRoot
        Invoke-Gate "API startup and fail-closed tests" "uv" @(
            "run", "--project", "apps/api", "pytest", "-q", "apps/api/tests/test_main.py", "-k", "readiness or live_health"
        )
        Invoke-Gate "Web dependency install" "npm" @("ci", "--ignore-scripts") $webRoot
        Invoke-Gate "Web dependency audit" "npm" @("audit", "--audit-level=high") $webRoot
        Invoke-Gate "Web format" "npm" @("run", "format:check") $webRoot
        Invoke-Gate "Web typecheck" "npm" @("run", "typecheck") $webRoot
        Invoke-Gate "Web lint" "npm" @("run", "lint") $webRoot
        Invoke-Gate "Web unit tests" "npm" @("test", "--", "--run") $webRoot
        Invoke-Gate "Web Nginx contract" "npm" @("run", "check:nginx-config") $webRoot
        Invoke-Gate "Web API drift" "npm" @("run", "check:api-drift") $webRoot
        Invoke-Gate "Web production build" "npm" @("run", "build") $webRoot
        $savedNoColor = if (Test-Path Env:NO_COLOR) { (Get-Item Env:NO_COLOR).Value } else { $null }
        try {
            Remove-Item Env:NO_COLOR -ErrorAction SilentlyContinue
            Invoke-Gate "Deterministic browser tests" "npx" @("playwright", "test", "--workers=1") $webRoot
        } finally {
            if ($null -ne $savedNoColor) { Set-Item Env:NO_COLOR $savedNoColor }
            else { Remove-Item Env:NO_COLOR -ErrorAction SilentlyContinue }
        }
        Invoke-Gate "Semantic Core verification" "mvn" @("--batch-mode", "verify") (Join-Path $root "services/semantic-core")
        Invoke-Gate "UI contract" "node" @((Join-Path $root ".agents/skills/build-databricks-ui/scripts/check-ui-contract.mjs"), (Join-Path $webRoot "src/styles.css"))
        Invoke-Gate "Implicit behavior contract" "pwsh" @("-NoProfile", "-File", (Join-Path $root "scripts/check_sprint8_implicit_behaviors.ps1"))
        Invoke-Gate "Sprint 10 repository contract" "python" @("scripts/check_sprint10_repository_contract.py")
        $leakMarker = "s10-validation-$([guid]::NewGuid().ToString('N'))"
        Invoke-Gate "Secret leak gate" "pwsh" @("-NoProfile", "-File", (Join-Path $root "scripts/check_secret_leaks.ps1"), "-Secret", $leakMarker)
        Invoke-Gate "Whitespace contract" "git" @("diff", "--check")
        Write-Evidence "passed"
        Write-Host "Validation passed. Evidence: $evidenceFile"
        exit 0
    } finally {
        Pop-Location
    }
} catch {
    $failure = $_.Exception.Message
    try { Write-Evidence "failed" $failure } catch { Write-Error "Could not write validation evidence: $($_.Exception.Message)" }
    Write-Error $failure
    exit 1
}
