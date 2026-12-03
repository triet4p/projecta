param(
    [string]$EvidencePath = "artifacts/connector-recovery.json"
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
if ($PSVersionTable.PSVersion.Major -lt 7) {
    throw "PowerShell 7 or newer is required."
}

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$apiRoot = Join-Path $root "apps/api"
$runId = [guid]::NewGuid().ToString("N")
$scratchRoot = Join-Path $root ".tmp/connector-recovery-$runId"
# Use a short per-run root so Unix-domain socket paths stay below AF_UNIX limits.
$socketRoot = if ($IsWindows) { $null } else { Join-Path $root ".tmp/pg-$runId" }
$sourceSocketDirectory = if ($IsWindows) { $null } else { Join-Path $socketRoot "source" }
$destinationSocketDirectory = if ($IsWindows) { $null } else { Join-Path $socketRoot "destination" }
$sourceData = Join-Path $scratchRoot "source/postgres"
$destinationData = Join-Path $scratchRoot "destination/postgres"
$sourceEvidence = Join-Path $scratchRoot "source/evidence"
$destinationRoot = Join-Path $scratchRoot "destination/restore"
$destinationEvidence = Join-Path $destinationRoot "evidence"
$backupPath = Join-Path $scratchRoot "backup"
$passwordFile = Join-Path $scratchRoot "postgres-password"
$sourceLog = Join-Path $scratchRoot "source/postgres.log"
$destinationLog = Join-Path $scratchRoot "destination/postgres.log"
$evidenceFile = [IO.Path]::GetFullPath([IO.Path]::Combine($root, $EvidencePath))
$relativeEvidencePath = [IO.Path]::GetRelativePath($root, $evidenceFile)
if (
    [IO.Path]::IsPathRooted($relativeEvidencePath) -or
    $relativeEvidencePath -eq ".." -or
    $relativeEvidencePath.StartsWith(".." + [IO.Path]::DirectorySeparatorChar) -or
    $relativeEvidencePath.StartsWith(".." + [IO.Path]::AltDirectorySeparatorChar)
) {
    throw "EvidencePath must stay inside the repository."
}

function Resolve-PostgresTools {
    $binaryDirectory = $env:PROJECTA_POSTGRES_BIN
    if ([string]::IsNullOrWhiteSpace($binaryDirectory)) {
        $pgConfig = Get-Command pg_config -CommandType Application -ErrorAction SilentlyContinue |
            Select-Object -First 1
        if ($null -ne $pgConfig) {
            $configuredDirectory = & $pgConfig.Source --bindir 2>$null | Select-Object -Last 1
            if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($configuredDirectory)) {
                $binaryDirectory = ([string]$configuredDirectory).Trim()
            }
        }
    }

    $tools = @{}
    $extension = if ($IsWindows) { ".exe" } else { "" }
    foreach ($name in @("initdb", "pg_ctl", "createdb", "pg_isready", "psql", "pg_dump", "pg_restore")) {
        if (-not [string]::IsNullOrWhiteSpace($binaryDirectory)) {
            $candidate = Join-Path $binaryDirectory ($name + $extension)
            if (-not (Test-Path -LiteralPath $candidate -PathType Leaf)) {
                throw "Native PostgreSQL tool '$name' is unavailable in PROJECTA_POSTGRES_BIN."
            }
            $tools[$name] = (Resolve-Path -LiteralPath $candidate).Path
            continue
        }
        $command = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue |
            Select-Object -First 1
        if ($null -eq $command) {
            throw "Native PostgreSQL server and client tools are required; missing '$name'."
        }
        $tools[$name] = $command.Source
    }

    $directories = @($tools.Values | ForEach-Object { [IO.Path]::GetDirectoryName([string]$_) } | Select-Object -Unique)
    if ($directories.Count -ne 1) {
        throw "Native PostgreSQL tools must come from one installation directory."
    }
    return @{
        Tools = $tools
        BinDirectory = [string]$directories[0]
    }
}

$postgresInstallation = Resolve-PostgresTools
$postgresTools = $postgresInstallation.Tools
$postgresBinDirectory = $postgresInstallation.BinDirectory
$uvCommand = Get-Command uv -CommandType Application -ErrorAction Stop | Select-Object -First 1
$uv = $uvCommand.Source
$password = [Convert]::ToBase64String([Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
$password = $password.Replace("+", "-").Replace("/", "_")
$results = [System.Collections.Generic.List[object]]::new()
$clusters = [System.Collections.Generic.List[object]]::new()
$savedEnvironment = @{}
$backupChecksums = @{}
$failure = $null
$exitCode = 0
$cleanupFailed = $false

function Set-ProcessEnvironment([string]$Name, [string]$Value) {
    if (-not $savedEnvironment.ContainsKey($Name)) {
        $savedEnvironment[$Name] = [Environment]::GetEnvironmentVariable($Name, "Process")
    }
    [Environment]::SetEnvironmentVariable($Name, $Value, "Process")
}

function Restore-Environment {
    foreach ($entry in $savedEnvironment.GetEnumerator()) {
        [Environment]::SetEnvironmentVariable($entry.Key, $entry.Value, "Process")
    }
}

function Protect-Text([string]$Text) {
    if (-not [string]::IsNullOrEmpty($password) -and $Text.Contains($password)) {
        return $Text.Replace($password, "[redacted]")
    }
    return $Text
}

function Invoke-Recorded([string]$Name, [scriptblock]$Command, [switch]$ExpectedFailure) {
    $startedAt = [DateTime]::UtcNow
    $output = @(& $Command 2>&1 | ForEach-Object { [string]$_ })
    $commandExitCode = if ($null -eq $LASTEXITCODE) { 0 } else { [int]$LASTEXITCODE }
    $safeOutput = @($output | Select-Object -Last 50 | ForEach-Object { Protect-Text $_ })
    $results.Add([pscustomobject]@{
        name = $Name
        startedAt = $startedAt.ToString("o")
        finishedAt = [DateTime]::UtcNow.ToString("o")
        expectedFailure = [bool]$ExpectedFailure
        exitCode = $commandExitCode
        output = $safeOutput
    })
    $safeOutput | Select-Object -Last 10 | ForEach-Object { Write-Host $_ }
    return [pscustomobject]@{
        ExitCode = $commandExitCode
        Output = $safeOutput
    }
}

function Invoke-Checked([string]$Name, [scriptblock]$Command) {
    $result = Invoke-Recorded $Name $Command
    if ($result.ExitCode -ne 0) {
        throw "$Name failed with exit code $($result.ExitCode)."
    }
    return $result.Output
}

function Invoke-ExpectedFailure([string]$Name, [scriptblock]$Command) {
    $result = Invoke-Recorded $Name $Command -ExpectedFailure
    if ($result.ExitCode -eq 0) {
        throw "$Name unexpectedly succeeded."
    }
    return $result.Output
}

function Get-FreeLoopbackPort {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    try {
        return [int]$listener.LocalEndpoint.Port
    } finally {
        $listener.Stop()
    }
}

function Wait-Postgres([object]$Cluster) {
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    do {
        try {
            & $postgresTools["pg_isready"] --host 127.0.0.1 --port $Cluster.Port --username connector --dbname postgres 2>$null | Out-Null
            if ($LASTEXITCODE -eq 0) { return }
        } catch { }
        if ([DateTime]::UtcNow -ge $deadline) {
            throw "$($Cluster.Name) PostgreSQL did not become ready."
        }
        Start-Sleep -Seconds 1
    } while ($true)
}

function Start-PostgresServer([string]$Name, [string]$DataDirectory, [string]$LogPath, [string]$SocketDirectory, [int]$Port) {
    $startedAt = [DateTime]::UtcNow
    $startInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $postgresTools["pg_ctl"]
    $startInfo.UseShellExecute = $false
    $startInfo.ArgumentList.Add("-D")
    $startInfo.ArgumentList.Add($DataDirectory)
    $startInfo.ArgumentList.Add("-l")
    $startInfo.ArgumentList.Add($LogPath)
    $startInfo.ArgumentList.Add("-o")
    $serverOptions = "-h 127.0.0.1 -p $Port"
    if (-not $IsWindows) {
        New-Item -ItemType Directory -Path $SocketDirectory -Force | Out-Null
        $serverOptions += " -c unix_socket_directories='$SocketDirectory'"
    }
    $startInfo.ArgumentList.Add($serverOptions)
    $startInfo.ArgumentList.Add("-w")
    $startInfo.ArgumentList.Add("start")
    $process = $null
    try {
        $process = [System.Diagnostics.Process]::Start($startInfo)
        if ($null -eq $process) {
            throw "Could not start $Name PostgreSQL control process."
        }
        $process.WaitForExit()
        $exitCode = [int]$process.ExitCode
    } finally {
        if ($null -ne $process) {
            $process.Dispose()
        }
    }
    $output = @()
    if (Test-Path -LiteralPath $LogPath) {
        $output = @(Get-Content -LiteralPath $LogPath -Tail 10)
    }
    $safeOutput = @($output | ForEach-Object { Protect-Text $_ })
    $results.Add([pscustomobject]@{
        name = "Start $Name PostgreSQL"
        startedAt = $startedAt.ToString("o")
        finishedAt = [DateTime]::UtcNow.ToString("o")
        expectedFailure = $false
        exitCode = $exitCode
        output = $safeOutput
    })
    $safeOutput | Select-Object -Last 10 | ForEach-Object { Write-Host $_ }
    if ($exitCode -ne 0) {
        throw "Start $Name PostgreSQL failed with exit code $exitCode."
    }
}


function Start-Postgres([string]$Name, [string]$DataDirectory, [string]$LogPath, [string]$SocketDirectory) {
    $port = Get-FreeLoopbackPort
    New-Item -ItemType Directory -Path (Split-Path -Parent $DataDirectory) -Force | Out-Null
    $cluster = [pscustomobject]@{
        Name = $Name
        DataDirectory = $DataDirectory
        Port = $port
        LogPath = $LogPath
        Running = $false
    }
    Invoke-Checked "Initialize $Name PostgreSQL" {
        & $postgresTools["initdb"] -D $DataDirectory --username=connector "--pwfile=$passwordFile" --auth-host=scram-sha-256 --auth-local=scram-sha-256
    } | Out-Null
    Start-PostgresServer $Name $DataDirectory $LogPath $SocketDirectory $port
    $cluster.Running = $true
    $clusters.Add($cluster)
    Wait-Postgres $cluster
    Invoke-Checked "Create $Name application database" {
        & $postgresTools["createdb"] --host 127.0.0.1 --port $port --username connector --maintenance-db=postgres projecta_recovery
    } | Out-Null
    return $cluster
}

function Set-DatabaseEnvironment([int]$Port, [string]$EvidenceRoot) {
    foreach ($entry in @{
        PROJECTA_API_DISABLE_DOTENV = "true"
        PROJECTA_API_RUNTIME_MODE = "headless"
        PROJECTA_CONNECTOR_DATABASE_HOST = "127.0.0.1"
        PROJECTA_CONNECTOR_DATABASE_PORT = [string]$Port
        PROJECTA_CONNECTOR_DATABASE_NAME = "projecta_recovery"
        PROJECTA_CONNECTOR_DATABASE_USER = "connector"
        PROJECTA_CONNECTOR_DATABASE_PASSWORD = $password
        PROJECTA_EVIDENCE_ROOT = $EvidenceRoot
        PGHOST = "127.0.0.1"
        PGPORT = [string]$Port
        PGDATABASE = "projecta_recovery"
        PGUSER = "connector"
        PGPASSWORD = $password
        PGCONNECT_TIMEOUT = "5"
    }.GetEnumerator()) {
        Set-ProcessEnvironment $entry.Key ([string]$entry.Value)
    }
}

function Set-BackupEnvironment([int]$Port) {
    Set-ProcessEnvironment "PROJECTA_CONNECTOR_BACKUP_DATABASE_URL" "postgresql+psycopg://connector@127.0.0.1:$Port/projecta_recovery"
    Set-ProcessEnvironment "PROJECTA_CONNECTOR_BACKUP_DATABASE_PASSWORD" $password
    Set-ProcessEnvironment "PROJECTA_POSTGRES_BIN" $postgresBinDirectory
}

function Write-Evidence([string]$Status) {
    New-Item -ItemType Directory -Path (Split-Path -Parent $evidenceFile) -Force | Out-Null
    $payload = [pscustomobject]@{
        schemaVersion = "connector.recovery.v2"
        status = $Status
        sourceStore = "isolated native PostgreSQL"
        destinationStore = "isolated native PostgreSQL"
        evidenceStores = @("source", "destination")
        backupVersion = "connector-backup.v2"
        checksums = $backupChecksums
        failure = if ($failure) { Protect-Text $failure } else { $null }
        results = @($results)
    }
    $json = $payload | ConvertTo-Json -Depth 8
    if ($json.Contains($password)) {
        throw "Recovery evidence contains a forbidden value."
    }
    [IO.File]::WriteAllText($evidenceFile, $json + "`n", [Text.UTF8Encoding]::new($false))
}

try {
    $processEnvironment = [Environment]::GetEnvironmentVariables("Process")
    foreach ($name in @($processEnvironment.Keys)) {
        if ([string]$name -match '^(PROJECTA_|PG[A-Z0-9_]*$|POSTGRES_|DATABASE_URL$|OPENAI_API_KEY$|DEEPSEEK_API_KEY$|ANTHROPIC_API_KEY$|GITHUB_TOKEN$|GH_TOKEN$)') {
            $savedEnvironment[[string]$name] = [Environment]::GetEnvironmentVariable([string]$name, "Process")
            [Environment]::SetEnvironmentVariable([string]$name, $null, "Process")
        }
    }
    Set-ProcessEnvironment "PATH" ($postgresBinDirectory + [IO.Path]::PathSeparator + $env:PATH)
    Set-ProcessEnvironment "PROJECTA_POSTGRES_BIN" $postgresBinDirectory
    New-Item -ItemType Directory -Path $scratchRoot -Force | Out-Null
    if (-not $IsWindows) {
        $privateMode = [IO.UnixFileMode]::UserRead -bor [IO.UnixFileMode]::UserWrite -bor [IO.UnixFileMode]::UserExecute
        New-Item -ItemType Directory -Path $socketRoot -Force | Out-Null
        [IO.File]::SetUnixFileMode($socketRoot, $privateMode)
        [IO.File]::SetUnixFileMode($scratchRoot, $privateMode)
    }
    New-Item -ItemType Directory -Path $sourceEvidence -Force | Out-Null
    [IO.File]::WriteAllText($passwordFile, $password, [Text.UTF8Encoding]::new($false))
    Set-ProcessEnvironment "PGPASSWORD" $password
    Set-ProcessEnvironment "PGUSER" "connector"
    Set-ProcessEnvironment "PGCONNECT_TIMEOUT" "5"

    $source = Start-Postgres "source" $sourceData $sourceLog $sourceSocketDirectory
    Set-DatabaseEnvironment $source.Port $sourceEvidence
    Invoke-Checked "Apply connector migrations to source" {
        & $uv run --project $apiRoot python -m projecta_api.operational.migrate upgrade
    } | Out-Null
    Invoke-Checked "Seed source installation, run, cursor, and evidence" {
        & $uv run --project $apiRoot python (Join-Path $root "scripts/connector_recovery_fixture.py") seed
    } | Out-Null
    Set-BackupEnvironment $source.Port
    Invoke-Checked "Create PostgreSQL and evidence backup" {
        & $uv run --project $apiRoot python (Join-Path $root "scripts/connector_backup.py") backup --output $backupPath --evidence-root $sourceEvidence --confirm-quiesced
    } | Out-Null
    $manifestPath = Join-Path $backupPath "manifest.json"
    $backupManifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json -AsHashtable
    if ($backupManifest.backupVersion -ne "connector-backup.v2") {
        throw "Recovery backup version is unsupported."
    }
    foreach ($name in @("connector-postgres.dump", "connector-evidence.tar")) {
        $digest = [string]$backupManifest.files[$name].sha256
        if ($digest -notmatch '^sha256:[0-9a-f]{64}$') {
            throw "Recovery backup checksum is missing."
        }
        $backupChecksums[$name] = $digest
    }
    Invoke-Checked "Stop source PostgreSQL before restore" {
        & $postgresTools["pg_ctl"] -D $source.DataDirectory -m fast -w stop
    } | Out-Null
    $source.Running = $false

    $destination = Start-Postgres "destination" $destinationData $destinationLog $destinationSocketDirectory
    Set-DatabaseEnvironment $destination.Port $destinationEvidence
    Set-BackupEnvironment $destination.Port
    Invoke-Checked "Seed destination-only state before refused restore" {
        & $postgresTools["psql"] -X --host 127.0.0.1 --port $destination.Port --username connector --dbname projecta_recovery --set ON_ERROR_STOP=1 --command "CREATE TABLE recovery_guard (marker text PRIMARY KEY); INSERT INTO recovery_guard VALUES ('preserved-target-state');"
    } | Out-Null

    $originalManifest = [IO.File]::ReadAllText($manifestPath)
    $tamperedManifest = ConvertFrom-Json -InputObject $originalManifest -AsHashtable
    $tamperedManifest.files["connector-evidence.tar"].sha256 = "sha256:" + ("0" * 64)
    [IO.File]::WriteAllText(
        $manifestPath,
        ($tamperedManifest | ConvertTo-Json -Depth 8),
        [Text.UTF8Encoding]::new($false)
    )
    try {
        $refusedOutput = Invoke-ExpectedFailure "Refuse a backup with an altered evidence checksum" {
            & $uv run --project $apiRoot python (Join-Path $root "scripts/connector_recovery_drill.py") --backup $backupPath --isolated-root $destinationRoot --confirm-isolated
        }
        if (-not (($refusedOutput -join "`n").Contains("BACKUP_CHECKSUM_MISMATCH"))) {
            throw "Tampered recovery backup was refused for an unexpected reason."
        }
    } finally {
        [IO.File]::WriteAllText($manifestPath, $originalManifest, [Text.UTF8Encoding]::new($false))
    }
    if (Test-Path -LiteralPath $destinationRoot) {
        throw "Refused restore changed the isolated evidence destination."
    }
    $guard = Invoke-Checked "Verify destination state survived refused restore" {
        & $postgresTools["psql"] -X --host 127.0.0.1 --port $destination.Port --username connector --dbname projecta_recovery --no-align --tuples-only --command "SELECT marker FROM recovery_guard"
    }
    if (@($guard) -notcontains "preserved-target-state") {
        throw "Refused restore lost pre-existing destination state."
    }

    Invoke-Checked "Restore backup into isolated destination" {
        & $uv run --project $apiRoot python (Join-Path $root "scripts/connector_recovery_drill.py") --backup $backupPath --isolated-root $destinationRoot --confirm-isolated
    } | Out-Null
    Set-DatabaseEnvironment $destination.Port $destinationEvidence
    Invoke-Checked "Verify restored state, replay, cursor, and evidence readback" {
        & $uv run --project $apiRoot python (Join-Path $root "scripts/connector_recovery_fixture.py") verify
    } | Out-Null

    Invoke-Checked "Stop destination PostgreSQL after verification" {
        & $postgresTools["pg_ctl"] -D $destination.DataDirectory -m fast -w stop
    } | Out-Null
    $destination.Running = $false
    $serverLogs = @()
    foreach ($logPath in @($source.LogPath, $destination.LogPath)) {
        if (Test-Path -LiteralPath $logPath) {
            $serverLogs += [IO.File]::ReadAllText($logPath)
        }
    }
    if (($serverLogs -join "`n").Contains($password) -or ($serverLogs -join "`n").Contains("secretReference")) {
        throw "Recovery PostgreSQL logs leaked a forbidden value."
    }
    Write-Evidence "passed"
    Write-Host "Native isolated connector recovery passed. Evidence: $evidenceFile"
} catch {
    $failure = Protect-Text $_.Exception.Message
    $exitCode = 1
    try {
        Write-Evidence "failed"
    } catch {
        Write-Error "Could not write recovery evidence: $(Protect-Text $_.Exception.Message)" -ErrorAction Continue
    }
    Write-Error $failure -ErrorAction Continue
} finally {
    for ($index = $clusters.Count - 1; $index -ge 0; $index--) {
        $cluster = $clusters[$index]
        if (-not $cluster.Running) { continue }
        $stopOutput = @(& $postgresTools["pg_ctl"] -D $cluster.DataDirectory -m fast -w stop 2>&1)
        $stopExitCode = [int]$LASTEXITCODE
        if ($stopExitCode -ne 0) {
            $stopOutput = @(& $postgresTools["pg_ctl"] -D $cluster.DataDirectory -m immediate -w stop 2>&1)
            $stopExitCode = [int]$LASTEXITCODE
        }
        if ($stopExitCode -eq 0) {
            $cluster.Running = $false
        } else {
            $cleanupFailed = $true
            Write-Error "Could not stop temporary $($cluster.Name) PostgreSQL cluster." -ErrorAction Continue
        }
    }
    if (-not $cleanupFailed -and (Test-Path -LiteralPath $scratchRoot)) {
        try {
            Remove-Item -LiteralPath $scratchRoot -Recurse -Force
        } catch {
            $cleanupFailed = $true
            Write-Error "Could not remove temporary recovery data." -ErrorAction Continue
        }
    }
    if (-not $cleanupFailed -and -not $IsWindows -and (Test-Path -LiteralPath $socketRoot)) {
        try {
            Remove-Item -LiteralPath $socketRoot -Recurse -Force
        } catch {
            $cleanupFailed = $true
            Write-Error "Could not remove temporary recovery data." -ErrorAction Continue
        }
    }
    if ($cleanupFailed) { $exitCode = 1 }
    Restore-Environment
}

exit $exitCode
