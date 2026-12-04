param(
    [string]$JenaHome = $env:JENA_HOME,
    [string]$JavaHome = $env:JAVA_HOME,
    [switch]$KeepServices,
    [switch]$SkipVerification,
    [string]$ServiceInfoPath,
    [string]$StopSignalPath,
    [string]$TrustedProjectId = 'ecommerce-checkout',
    [string]$TrustedActorId = 'le',
    [string]$AcceptanceProjects = '',
    [int]$ServiceHoldTimeoutSeconds = 1800
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

if ($PSVersionTable.PSVersion.Major -lt 7) {
    throw 'PowerShell 7 or newer is required.'
}

if ($SkipVerification -and -not $KeepServices) {
    throw 'SkipVerification is valid only while holding services for a dependent native test.'
}
if ($KeepServices -and ([string]::IsNullOrWhiteSpace($ServiceInfoPath) -or [string]::IsNullOrWhiteSpace($StopSignalPath))) {
    throw 'KeepServices requires ServiceInfoPath and StopSignalPath.'
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$semanticRoot = Join-Path $repoRoot 'services/semantic-core'
$ontologyRoot = Join-Path $repoRoot 'ontology'
$shapesRoot = Join-Path $ontologyRoot 'shapes'
$scratchParent = Join-Path $repoRoot '.tmp'
$scratchRoot = Join-Path $scratchParent ("native-semantic-" + [guid]::NewGuid().ToString('N'))
if ([string]::IsNullOrWhiteSpace($JavaHome)) {
    $javaCommand = if ($IsWindows) { 'java.exe' } else { 'java' }
    $java = (Get-Command $javaCommand -ErrorAction Stop).Source
} else {
    $JavaHome = (Resolve-Path -LiteralPath $JavaHome).Path
    $javaName = if ($IsWindows) { 'java.exe' } else { 'java' }
    $java = Join-Path $JavaHome (Join-Path 'bin' $javaName)
    if (-not (Test-Path -LiteralPath $java -PathType Leaf)) {
        throw "The selected Java home does not contain bin/${javaName}: $JavaHome"
    }
}
$maven = (Get-Command mvn -ErrorAction Stop).Source
$uv = (Get-Command uv -ErrorAction Stop).Source
$services = [System.Collections.Generic.List[object]]::new()
$environmentNames = @(
    'TEMP', 'TMP', 'PATH', 'JAVA_HOME', 'JENA_HOME', 'FUSEKI_BASE', 'FUSEKI_BASE_URL',
    'FUSEKI_DATASET_URL', 'PROJECTA_FUSEKI_BOOTSTRAP_MARKER_FILE',
    'PROJECTA_BOOTSTRAP_ACCEPTANCE_PROJECTS', 'ONTOLOGY_DIRECTORY',
    'PROJECTA_SHAPES_DIRECTORY', 'SEMANTIC_CORE_HOST', 'SEMANTIC_CORE_PORT',
    'SEMANTIC_CORE_HTTP_URL', 'SEMANTIC_CORE_TRUSTED_PROJECT_ID',
    'SEMANTIC_CORE_TRUSTED_ACTOR_ID', 'PROJECTA_LOCAL_CONTROL_PIPE'
)
$originalEnvironment = @{}
foreach ($name in $environmentNames) {
    $originalEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}
$failed = $false

function Invoke-CheckedCommand {
    param(
        [string]$Name,
        [string]$Executable,
        [string[]]$Arguments,
        [string]$WorkingDirectory
    )

    Write-Host "==> $Name"
    Push-Location $WorkingDirectory
    try {
        & $Executable @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "$Name failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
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

function Start-JavaService {
    param(
        [string]$Name,
        [string]$MainClass,
        [string[]]$Arguments,
        [System.Collections.IDictionary]$Environment = @{}
    )

    $target = Join-Path $semanticRoot 'target'
    $classPath = (Join-Path $target 'classes') + [System.IO.Path]::PathSeparator + (Join-Path $target 'lib/*')
    $startInfo = [System.Diagnostics.ProcessStartInfo]::new()
    $startInfo.FileName = $java
    $startInfo.Environment["JAVA_HOME"] = $JavaHome
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardInput = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    [void]$startInfo.ArgumentList.Add('-cp')
    [void]$startInfo.ArgumentList.Add($classPath)
    [void]$startInfo.ArgumentList.Add($MainClass)
    foreach ($argument in $Arguments) {
        [void]$startInfo.ArgumentList.Add($argument)
    }
    foreach ($entry in $Environment.GetEnumerator()) {
        $startInfo.Environment[$entry.Key] = [string]$entry.Value
    }

    $process = [System.Diagnostics.Process]::new()
    $process.StartInfo = $startInfo
    if (-not $process.Start()) {
        throw "Could not start $Name."
    }
    return [pscustomobject]@{
        Name = $Name
        Process = $process
        StandardOutput = $process.StandardOutput.ReadToEndAsync()
        StandardError = $process.StandardError.ReadToEndAsync()
    }
}

function Get-ServiceOutput {
    param([pscustomobject]$Service)

    return "stdout:`n$($Service.StandardOutput.GetAwaiter().GetResult())`nstderr:`n$($Service.StandardError.GetAwaiter().GetResult())"
}

function Wait-HttpReady {
    param(
        [string]$Name,
        [string]$Uri,
        [pscustomobject]$Service
    )

    $deadline = [DateTime]::UtcNow.AddSeconds(60)
    while ([DateTime]::UtcNow -lt $deadline) {
        if ($Service.Process.HasExited) {
            throw "$Name exited before readiness (code $($Service.Process.ExitCode)).`n$(Get-ServiceOutput $Service)"
        }
        try {
            $response = Invoke-WebRequest -Uri $Uri -TimeoutSec 3 -SkipHttpErrorCheck
            if ($response.StatusCode -eq 200) {
                Write-Host "$Name ready at $Uri"
                return
            }
        } catch {
            Start-Sleep -Milliseconds 500
        }
        Start-Sleep -Milliseconds 500
    }
    throw "$Name did not become ready within 60 seconds at $Uri."
}

function Stop-JavaService {
    param(
        [pscustomobject]$Service,
        [bool]$ShowOutput
    )

    if ($Service.Process.HasExited) {
        $Service.Process.WaitForExit()
    } else {
        try {
            $Service.Process.StandardInput.WriteLine('stop')
            $Service.Process.StandardInput.Flush()
        } catch [System.IO.IOException] {
            # The service may have closed its private control pipe while exiting.
        }
        if (-not $Service.Process.WaitForExit(15000)) {
            $Service.Process.Kill($true)
            $Service.Process.WaitForExit()
        }
    }
    if ($ShowOutput) {
        Write-Host "[$($Service.Name)] $(Get-ServiceOutput $Service)"
    }
    $Service.Process.Dispose()
}

try {
    New-Item -ItemType Directory -Path $scratchRoot -Force | Out-Null

    if (-not [string]::IsNullOrWhiteSpace($JavaHome)) {
        $env:JAVA_HOME = $JavaHome
        $env:PATH = "$(Join-Path $JavaHome 'bin')$([System.IO.Path]::PathSeparator)$env:PATH"
    }
    $env:TEMP = $scratchRoot
    $env:TMP = $scratchRoot
    $env:FUSEKI_BASE = Join-Path $scratchRoot 'fuseki-base'
    New-Item -ItemType Directory -Path $env:FUSEKI_BASE -Force | Out-Null
    $env:PROJECTA_FUSEKI_BOOTSTRAP_MARKER_FILE = ''
    $env:PROJECTA_BOOTSTRAP_ACCEPTANCE_PROJECTS = $AcceptanceProjects

    $pom = Join-Path $semanticRoot 'pom.xml'
    $versionMatch = Select-String -Path $pom -Pattern '<jena.version>(?<version>[^<]+)</jena.version>'
    if (-not $versionMatch) {
        throw 'Could not read the pinned Jena version from the Semantic Core Maven project.'
    }
    $jenaVersion = $versionMatch.Matches[0].Groups['version'].Value

    $riotName = if ($IsWindows) { 'riot.bat' } else { 'riot' }
    $shaclName = if ($IsWindows) { 'shacl.bat' } else { 'shacl' }
    if ([string]::IsNullOrWhiteSpace($JenaHome)) {
        $installedRiot = Get-Command $riotName -ErrorAction SilentlyContinue
        if (-not $installedRiot -and $IsWindows) {
            $installedRiot = Get-Command 'riot' -ErrorAction SilentlyContinue
        }
        if ($installedRiot -and $installedRiot.Source) {
            $JenaHome = Split-Path (Split-Path $installedRiot.Source -Parent) -Parent
        } else {
            $JenaHome = Join-Path $scratchRoot "apache-jena-$jenaVersion"
            $archive = Join-Path $scratchRoot "apache-jena-$jenaVersion.tar.gz"
            $archiveUrl = "https://archive.apache.org/dist/jena/binaries/apache-jena-$jenaVersion.tar.gz"
            Write-Host "Downloading Apache Jena $jenaVersion into isolated scratch space."
            Invoke-WebRequest -Uri $archiveUrl -OutFile $archive -UseBasicParsing
            $tarCommand = if ($IsWindows) { 'tar.exe' } else { 'tar' }
            & (Get-Command $tarCommand -ErrorAction Stop).Source -xzf $archive -C $scratchRoot
            if ($LASTEXITCODE -ne 0) {
                throw "Could not extract the pinned Apache Jena archive (exit code $LASTEXITCODE)."
            }
            Remove-Item -LiteralPath $archive -Force
        }
    }
    $JenaHome = (Resolve-Path -LiteralPath $JenaHome).Path
    $jenaScriptDirectory = @('bin', 'bat') |
        ForEach-Object { Join-Path $JenaHome $_ } |
        Where-Object {
            (Test-Path (Join-Path $_ $riotName)) -and
            (Test-Path (Join-Path $_ $shaclName))
        } |
        Select-Object -First 1
    if (-not $jenaScriptDirectory) {
        throw "JENA_HOME does not contain the pinned Jena riot and shacl tools: $JenaHome"
    }
    $env:JENA_HOME = $JenaHome
    $env:PATH = "$jenaScriptDirectory$([System.IO.Path]::PathSeparator)$env:PATH"
    $riot = Join-Path $jenaScriptDirectory $riotName
    $jenaVersionOutput = (& $riot --version 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $jenaVersionOutput -notmatch [regex]::Escape($jenaVersion)) {
        throw "Jena CLI version must match $jenaVersion; observed: $jenaVersionOutput"
    }
    Write-Host "Using Apache Jena $jenaVersion."

    Invoke-CheckedCommand 'Ontology syntax, SHACL and competency validation' $uv @(
        'run', '--script', (Join-Path $repoRoot 'scripts/validate_ontology.py'), $ontologyRoot
    ) $repoRoot

    Invoke-CheckedCommand 'Build Semantic Core runtime dependencies' $maven @(
        '--batch-mode', '-DskipTests', '-Dspotless.check.skip=true', 'package'
    ) $semanticRoot

    $tdbDirectory = Join-Path $scratchRoot 'tdb2'
    $tdbLocation = [System.IO.Path]::GetFullPath($tdbDirectory).Replace('\', '/').Replace('"', '\"')
    $configPath = Join-Path $scratchRoot 'fuseki-config.ttl'
    $config = @"
@prefix fuseki: <http://jena.apache.org/fuseki#> .
@prefix tdb2: <http://jena.apache.org/2016/tdb#> .

[] a fuseki:Server ;
    fuseki:services ( <#projecta-service> ) .

<#projecta-service> a fuseki:Service ;
    fuseki:name "projecta" ;
    fuseki:serviceQuery "query" ;
    fuseki:serviceUpdate "update" ;
    fuseki:serviceReadGraphStore "get" ;
    fuseki:serviceReadWriteGraphStore "data" ;
    fuseki:dataset <#projecta-dataset> .

<#projecta-dataset> a tdb2:DatasetTDB2 ;
    tdb2:location "$tdbLocation" .
"@
    [System.IO.File]::WriteAllText($configPath, $config, [System.Text.UTF8Encoding]::new($false))

    $fusekiPort = Get-LoopbackPort
    $fusekiBaseUrl = "http://127.0.0.1:$fusekiPort/projecta"
    $fuseki = Start-JavaService 'Fuseki/TDB2' 'org.projecta.semanticcore.LocalFusekiServer' @(
        [string]$fusekiPort, $configPath
    ) @{ FUSEKI_BASE = $env:FUSEKI_BASE }
    $services.Add($fuseki)
    Wait-HttpReady 'Fuseki/TDB2' "$fusekiBaseUrl/query?query=ASK%7B%7D" $fuseki

    $env:ONTOLOGY_DIRECTORY = $ontologyRoot
    $env:FUSEKI_DATASET_URL = $fusekiBaseUrl
    Invoke-CheckedCommand 'Bootstrap ontology in isolated TDB2' $uv @(
        'run', '--no-project', '--python', '3.12', '--with', 'rdflib==7.6.0',
        'python', (Join-Path $repoRoot 'scripts/bootstrap_fuseki.py')
    ) $repoRoot

    $corePort = Get-LoopbackPort
    $coreBaseUrl = "http://127.0.0.1:$corePort"
    $env:FUSEKI_BASE_URL = $fusekiBaseUrl
    $env:PROJECTA_SHAPES_DIRECTORY = $shapesRoot
    $env:SEMANTIC_CORE_HOST = '127.0.0.1'
    $env:SEMANTIC_CORE_PORT = [string]$corePort
    $env:SEMANTIC_CORE_HTTP_URL = $coreBaseUrl
    $env:SEMANTIC_CORE_TRUSTED_PROJECT_ID = $TrustedProjectId
    $env:SEMANTIC_CORE_TRUSTED_ACTOR_ID = $TrustedActorId
    $core = Start-JavaService 'Semantic Core' 'org.projecta.semanticcore.SemanticCoreApplication' @() @{
        FUSEKI_BASE_URL = $fusekiBaseUrl
        PROJECTA_SHAPES_DIRECTORY = $shapesRoot
        SEMANTIC_CORE_HOST = '127.0.0.1'
        SEMANTIC_CORE_PORT = [string]$corePort
        SEMANTIC_CORE_TRUSTED_PROJECT_ID = $TrustedProjectId
        SEMANTIC_CORE_TRUSTED_ACTOR_ID = $TrustedActorId
        PROJECTA_LOCAL_CONTROL_PIPE = '1'
        FUSEKI_BASE = $env:FUSEKI_BASE
    }
    $services.Add($core)
    Wait-HttpReady 'Semantic Core' "$coreBaseUrl/health/ready" $core

    if (-not $SkipVerification) {
        Invoke-CheckedCommand 'Semantic Core and remote Fuseki/TDB2 integration tests' $maven @(
            '--batch-mode', '-Dspotless.check.skip=true', 'verify'
        ) $semanticRoot
        Write-Host 'Native semantic acceptance passed.'
    } else {
        Write-Host 'Native Semantic Core services are ready for dependent acceptance.'
    }

    if ($KeepServices) {
        $serviceInfo = [pscustomobject]@{
            status = 'ready'
            coreBaseUrl = $coreBaseUrl
            fusekiBaseUrl = $fusekiBaseUrl
        } | ConvertTo-Json -Compress
        [System.IO.File]::WriteAllText($ServiceInfoPath, $serviceInfo, [System.Text.UTF8Encoding]::new($false))
        $holdDeadline = [DateTime]::UtcNow.AddSeconds($ServiceHoldTimeoutSeconds)
        while (-not (Test-Path -LiteralPath $StopSignalPath -PathType Leaf)) {
            foreach ($service in $services) {
                if ($service.Process.HasExited) {
                    throw "$($service.Name) exited while native system acceptance was using it."
                }
            }
            if ([DateTime]::UtcNow -ge $holdDeadline) {
                throw 'Native Semantic Core service hold exceeded its deadline.'
            }
            Start-Sleep -Milliseconds 500
        }
    }
} catch {
    $failed = $true
    throw
} finally {
    for ($index = $services.Count - 1; $index -ge 0; $index--) {
        Stop-JavaService $services[$index] $failed
    }
    foreach ($name in $environmentNames) {
        $value = $originalEnvironment[$name]
        if ($null -eq $value) {
            [Environment]::SetEnvironmentVariable($name, $null, 'Process')
        } else {
            [Environment]::SetEnvironmentVariable($name, $value, 'Process')
        }
    }
    if (Test-Path -LiteralPath $scratchRoot) {
        Remove-Item -LiteralPath $scratchRoot -Recurse -Force
    }
}
