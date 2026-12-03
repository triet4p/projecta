param(
    [int]$StartupTimeoutSeconds = 300
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true
$ProgressPreference = "SilentlyContinue"
if ($PSVersionTable.PSVersion.Major -lt 7) {
    throw "PowerShell 7 or newer is required."
}

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
. (Join-Path $PSScriptRoot "native_process_diagnostics.ps1")
$apiRoot = Join-Path $root "apps/api"
$webRoot = Join-Path $root "apps/web"
$semanticRunner = Join-Path $root "scripts/run_native_semantic_tests.ps1"
$databaseHelper = Join-Path $root "scripts/native_postgres_test_db.py"
$scratchRoot = Join-Path $root (".tmp/native-system-" + [guid]::NewGuid().ToString("N"))
$semanticInfoPath = Join-Path $scratchRoot "semantic.json"
$semanticStopPath = Join-Path $scratchRoot "semantic.stop"
$databaseName = $null
$semanticProcess = $null
$semanticSetupFailed = $false
$apiProcess = $null
$childProcesses = [System.Collections.Generic.List[object]]::new()
$savedEnvironment = @{}
$runFailed = $false
$adminUrl = $env:PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL

if ([string]::IsNullOrWhiteSpace($adminUrl)) {
    throw "Set PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL to a loopback PostgreSQL maintenance URL ending in /postgres."
}

$commandNames = @(
    "pwsh", "uv", "npm", "npx"
)
$commands = @{}
foreach ($name in $commandNames) {
    $commands[$name] = (Get-Command $name -ErrorAction Stop).Source
}

$processEnvironment = [Environment]::GetEnvironmentVariables("Process")
foreach ($name in @($processEnvironment.Keys)) {
    if ([string]$name -match '^(PROJECTA_API_|PROJECTA_CONNECTOR_|PROJECTA_LLM_|PROJECTA_EVIDENCE_ROOT$|PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL$|PROJECTA_NATIVE_SYSTEM_DATABASE_NAME$|PROJECTA_TEST_BASE_URL$|SEMANTIC_CORE_|FUSEKI_|OPENAI_API_KEY$|DEEPSEEK_API_KEY$|ANTHROPIC_API_KEY$|GITHUB_TOKEN$|GH_TOKEN$)') {
        $savedEnvironment[[string]$name] = [Environment]::GetEnvironmentVariable([string]$name, "Process")
        [Environment]::SetEnvironmentVariable([string]$name, $null, "Process")
    }
}

function Get-LoopbackPort {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    try {
        return ([System.Net.IPEndPoint]$listener.LocalEndpoint).Port
    } finally {
        $listener.Stop()
    }
}

function Start-RedirectedProcess {
    param(
        [string]$FilePath,
        [string[]]$Arguments,
        [string]$WorkingDirectory,
        [string]$Name
    )
    $startInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $FilePath
    $startInfo.WorkingDirectory = $WorkingDirectory
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    foreach ($argument in $Arguments) {
        [void]$startInfo.ArgumentList.Add($argument)
    }
    $process = [System.Diagnostics.Process]::new()
    $process.StartInfo = $startInfo
    if (-not $process.Start()) {
        throw "Could not start $Name."
    }
    $entry = [pscustomobject]@{
        Name = $Name
        Process = $process
        StandardOutput = $process.StandardOutput.ReadToEndAsync()
        StandardError = $process.StandardError.ReadToEndAsync()
        StandardOutputPath = Join-Path $scratchRoot "$Name.stdout.log"
        StandardErrorPath = Join-Path $scratchRoot "$Name.stderr.log"
    }
    $childProcesses.Add($entry)
    return $entry
}

function Save-ProcessOutput {
    param([pscustomobject]$Child)
    if (-not $Child.Process.HasExited) {
        $Child.Process.Kill($true)
        $Child.Process.WaitForExit()
    }
    $standardOutput = $Child.StandardOutput.GetAwaiter().GetResult()
    $standardError = $Child.StandardError.GetAwaiter().GetResult()
    [System.IO.File]::WriteAllText($Child.StandardOutputPath, $standardOutput)
    [System.IO.File]::WriteAllText($Child.StandardErrorPath, $standardError)
}

function Stop-ProcessTree {
    param([pscustomobject]$Child)
    if (-not $Child.Process.HasExited) {
        $Child.Process.Kill($true)
        $Child.Process.WaitForExit()
    }
    Save-ProcessOutput $Child
}

function Invoke-CheckedCommand {
    param(
        [string]$Name,
        [string]$FilePath,
        [string[]]$Arguments,
        [string]$WorkingDirectory = $root
    )
    Write-Host "==> $Name"
    Push-Location $WorkingDirectory
    try {
        & $FilePath @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "$Name failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
    }
}

function Wait-HttpReady {
    param(
        [string]$Name,
        [string]$Uri,
        [pscustomobject]$Child
    )
    $deadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($Child.Process.HasExited) {
            throw "$Name exited before readiness (code $($Child.Process.ExitCode))."
        }
        try {
            $response = Invoke-WebRequest -Uri $Uri -TimeoutSec 3 -SkipHttpErrorCheck
            if ($response.StatusCode -eq 200) {
                Write-Host "$Name ready."
                return
            }
        } catch { }
        Start-Sleep -Milliseconds 500
    }
    throw "$Name did not become ready within $StartupTimeoutSeconds seconds."
}

function Wait-SemanticServices {
    param([pscustomobject]$Child)
    $deadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds + 600)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($Child.Process.HasExited) {
            throw "Native Semantic Core setup exited with code $($Child.Process.ExitCode)."
        }
        if (Test-Path -LiteralPath $semanticInfoPath -PathType Leaf) {
            $info = Get-Content -LiteralPath $semanticInfoPath -Raw | ConvertFrom-Json
            if ($info.status -eq "ready" -and $info.coreBaseUrl) {
                return [string]$info.coreBaseUrl
            }
        }
        Start-Sleep -Milliseconds 500
    }
    throw "Native Semantic Core did not become ready within the startup limit."
}

function Invoke-PythonDatabaseHelper {
    param([string[]]$Arguments)
    $output = @(& $commands["uv"] run --quiet --locked --project apps/api python $databaseHelper @Arguments 2>&1)
    if ($LASTEXITCODE -ne 0) {
        throw "Isolated PostgreSQL database operation failed."
    }
    if ($output.Count -eq 0) {
        return
    }
    return ($output | Select-Object -Last 1).ToString().Trim()
}

function Assert-SafeLogs {
    $logs = [System.Text.StringBuilder]::new()
    foreach ($child in $childProcesses) {
        foreach ($path in @($child.StandardOutputPath, $child.StandardErrorPath)) {
            if (Test-Path -LiteralPath $path -PathType Leaf) {
                [void]$logs.Append([System.IO.File]::ReadAllText($path))
            }
        }
    }
    $logText = $logs.ToString()
    $forbiddenValues = @(
        @{ Label = "trusted context secret"; Value = $env:PROJECTA_API_TRUSTED_CONTEXT_SECRET },
        @{ Label = "secret-store key"; Value = $env:PROJECTA_API_SECRET_STORE_MASTER_KEY },
        @{ Label = "browser credential"; Value = "real-browser-credential" },
        @{ Label = "secret reference field"; Value = "secretReference" },
        @{ Label = "ontology IRI"; Value = "https://w3id.org/projecta/" },
        @{ Label = "connector fixture reference"; Value = "fixture://project-a/message-001" }
    )
    foreach ($forbidden in $forbiddenValues) {
        if (-not [string]::IsNullOrEmpty($forbidden.Value) -and $logText.Contains($forbidden.Value)) {
            throw "Native service logs exposed the forbidden category: $($forbidden.Label)."
        }
    }
    Write-Host "Native API and Semantic Core logs contain no seeded credentials or connector payloads."
}

try {
    New-Item -ItemType Directory -Path $scratchRoot -Force | Out-Null
    $env:PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL = $adminUrl
    $env:PROJECTA_API_DISABLE_DOTENV = "true"
    $env:PROJECTA_API_RUNTIME_MODE = "experience"
    $env:PROJECTA_API_TRUSTED_CONTEXT_SECRET = [Convert]::ToBase64String([System.Security.Cryptography.RandomNumberGenerator]::GetBytes(32)).Replace("+", "-").Replace("/", "_")
    $env:PROJECTA_API_SECRET_STORE_MASTER_KEY = [Convert]::ToBase64String([System.Security.Cryptography.RandomNumberGenerator]::GetBytes(32)).Replace("+", "-").Replace("/", "_")
    $env:PROJECTA_API_EXPERIENCE_ACTOR_ID = "acceptance-reviewer"
    $env:PROJECTA_API_EXPERIENCE_PROJECT_CATALOG = "project-a,project-b"
    $env:PROJECTA_CONNECTOR_LOCAL_ADMIN_ENABLED = "true"
    $env:PROJECTA_API_OPERATIONAL_DATABASE_PATH = Join-Path $scratchRoot "operational.sqlite3"
    $env:PROJECTA_EVIDENCE_ROOT = Join-Path $scratchRoot "evidence"
    $webAssets = Join-Path $scratchRoot "web-assets"
    $env:PROJECTA_API_WEB_ASSETS_DIRECTORY = $webAssets
    $apiPort = Get-LoopbackPort
    $env:PROJECTA_API_PORT = [string]$apiPort
    $env:PROJECTA_TEST_BASE_URL = "http://127.0.0.1:$apiPort"

    $databaseName = Invoke-PythonDatabaseHelper @("create")
    if ($databaseName -notmatch '^projecta_native_[0-9a-f]{32}$') {
        throw "The database helper did not return an owned acceptance database name."
    }
    $env:PROJECTA_NATIVE_SYSTEM_DATABASE_NAME = $databaseName
    $databaseUri = [System.UriBuilder]::new($adminUrl)
    $databaseUri.Scheme = "postgresql"
    $databaseUri.Path = "/$databaseName"
    $env:PROJECTA_CONNECTOR_DATABASE_URL = ($databaseUri.Uri.AbsoluteUri -replace '^postgresql:', 'postgresql+psycopg:')

    $semanticArguments = @(
        "-NoProfile", "-File", $semanticRunner,
        "-KeepServices", "-SkipVerification",
        "-ServiceInfoPath", $semanticInfoPath,
        "-StopSignalPath", $semanticStopPath,
        "-TrustedProjectId", "project-a",
        "-TrustedActorId", "acceptance-reviewer",
        "-AcceptanceProjects", "project-a|Project A;project-b|Project B"
    )
    $semanticProcess = Start-RedirectedProcess $commands["pwsh"] $semanticArguments $root "semantic"
    try {
        $coreUrl = Wait-SemanticServices $semanticProcess
    } catch {
        $semanticSetupFailed = $true
        throw
    }
    $env:PROJECTA_API_SEMANTIC_CORE_URL = $coreUrl

    Invoke-CheckedCommand "Apply connector schema migrations to isolated PostgreSQL" $commands["uv"] @(
        "run", "--locked", "--project", $apiRoot, "alembic", "-c", (Join-Path $apiRoot "alembic.ini"),
        "upgrade", "head"
    ) $apiRoot
    Invoke-CheckedCommand "Build isolated production web assets" $commands["npm"] @(
        "run", "build", "--", "--outDir", $webAssets, "--emptyOutDir"
    ) $webRoot

    $apiArguments = @(
        "run", "--locked", "--project", $apiRoot, "python", "-m", "uvicorn",
        "--app-dir", (Join-Path $apiRoot "tests"), "native_system_app:app",
        "--host", "127.0.0.1", "--port", [string]$apiPort, "--no-access-log"
    )
    $apiProcess = Start-RedirectedProcess $commands["uv"] $apiArguments $apiRoot "api-first"
    Wait-HttpReady "Native API liveness" "$($env:PROJECTA_TEST_BASE_URL)/health/live" $apiProcess
    Wait-HttpReady "Native API readiness" "$($env:PROJECTA_TEST_BASE_URL)/health/ready" $apiProcess

    $savedContextSecret = $env:PROJECTA_API_TRUSTED_CONTEXT_SECRET
    Remove-Item Env:PROJECTA_API_TRUSTED_CONTEXT_SECRET
    try {
        Invoke-CheckedCommand "Native startup fail-closed and liveness tests" $commands["uv"] @(
            "run", "--locked", "--project", "apps/api", "pytest", "-q", "apps/api/tests/test_main.py", "-k", "readiness or live_health"
        ) $root
    } finally {
        $env:PROJECTA_API_TRUSTED_CONTEXT_SECRET = $savedContextSecret
    }

    Invoke-CheckedCommand "Native PostgreSQL connector, setup-registry, and GitHub fixture replay tests" $commands["uv"] @(
        "run", "--locked", "--project", "apps/api", "pytest", "-q",
        "apps/api/tests/test_connector_postgres_integration.py",
        "apps/api/tests/test_connector_authorization.py",
        "apps/api/tests/test_connector_public_api.py",
        "apps/api/tests/test_connector_secrets.py",
        "apps/api/tests/test_sprint11_github_mapping.py",
        "apps/api/tests/test_sprint11_github_setup.py",
        "apps/api/tests/test_sprint11_github_transport.py"
    ) $root

    Invoke-CheckedCommand "Run native browser credential and connector journeys" $commands["npx"] @(
        "playwright", "test", "--config=playwright.real.config.ts", "--workers=1",
        "--output", (Join-Path $scratchRoot "playwright-first"),
        "sprint7.real.spec.ts", "sprint10.real.spec.ts"
    ) $webRoot

    Stop-ProcessTree $apiProcess
    $apiProcess = $null
    $apiProcess = Start-RedirectedProcess $commands["uv"] $apiArguments $root "api-restarted"
    Wait-HttpReady "Restarted native API readiness" "$($env:PROJECTA_TEST_BASE_URL)/health/ready" $apiProcess
    Invoke-CheckedCommand "Verify durable connector state through the restarted native API" $commands["npx"] @(
        "playwright", "test", "--config=playwright.real.config.ts", "--workers=1",
        "--output", (Join-Path $scratchRoot "playwright-restart"), "sprint10.restart.real.spec.ts"
    ) $webRoot
    Stop-ProcessTree $apiProcess
    $apiProcess = $null

    New-Item -ItemType File -Path $semanticStopPath -Force | Out-Null
    if (-not $semanticProcess.Process.WaitForExit(30000)) {
        $semanticProcess.Process.Kill($true)
        $semanticProcess.Process.WaitForExit()
    }
    Save-ProcessOutput $semanticProcess
    $semanticProcess = $null

    Assert-SafeLogs
    $leakMarker = "native-acceptance-$([guid]::NewGuid().ToString('N'))"
    Invoke-CheckedCommand "Secret leak regression scan" $commands["pwsh"] @(
        "-NoProfile", "-File", (Join-Path $root "scripts/check_secret_leaks.ps1"), "-Secret", $leakMarker
    )
    Invoke-CheckedCommand "Sanitized GitHub evidence contract" $commands["uv"] @(
        "run", "--locked", "--project", "apps/api", "python", "scripts/check_sprint11_github_live_evidence.py"
    )
    Write-Host "Native system acceptance passed."
} catch {
    $runFailed = $true
    throw
} finally {
    if ($null -ne $apiProcess) {
        Stop-ProcessTree $apiProcess
    }
    if ($null -ne $semanticProcess) {
        if (-not (Test-Path -LiteralPath $semanticStopPath)) {
            New-Item -ItemType File -Path $semanticStopPath -Force | Out-Null
        }
        if (-not $semanticProcess.Process.WaitForExit(30000)) {
            $semanticProcess.Process.Kill($true)
            $semanticProcess.Process.WaitForExit()
        }
        Save-ProcessOutput $semanticProcess
        if ($semanticSetupFailed) {
            try {
                Write-ProcessFailureDiagnostics `
                    -Name $semanticProcess.Name `
                    -StandardOutputPath $semanticProcess.StandardOutputPath `
                    -StandardErrorPath $semanticProcess.StandardErrorPath `
                    -SensitiveValues @(
                        $adminUrl,
                        $env:PROJECTA_API_TRUSTED_CONTEXT_SECRET,
                        $env:PROJECTA_API_SECRET_STORE_MASTER_KEY,
                        $env:PROJECTA_CONNECTOR_DATABASE_URL,
                        "real-browser-credential",
                        "secretReference",
                        "https://w3id.org/projecta/",
                        "fixture://project-a/message-001"
                    )
            } catch {
                Write-Host "Could not emit Semantic Core diagnostics; preserving the original setup failure."
            }
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($databaseName)) {
        try {
            [void](Invoke-PythonDatabaseHelper @("drop", "--database", $databaseName))
        } catch {
            $runFailed = $true
            Write-Error "Failed to drop the acceptance-owned PostgreSQL database; its name is $databaseName." -ErrorAction Continue
        }
    }
    foreach ($entry in $savedEnvironment.GetEnumerator()) {
        [Environment]::SetEnvironmentVariable($entry.Key, $entry.Value, "Process")
    }
    if (Test-Path -LiteralPath $scratchRoot) {
        if ($runFailed) {
            Write-Host "Native acceptance diagnostics retained at $scratchRoot."
        } else {
            Remove-Item -LiteralPath $scratchRoot -Recurse -Force
        }
    }
}
