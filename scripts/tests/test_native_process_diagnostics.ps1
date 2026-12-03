$ErrorActionPreference = 'Stop'
$helperDirectory = Join-Path $PSScriptRoot '..'
$helperPath = (Resolve-Path (Join-Path $helperDirectory 'native_process_diagnostics.ps1')).Path
$testRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("native-diagnostics-" + [guid]::NewGuid().ToString('N'))
$stdoutPath = Join-Path $testRoot 'semantic.stdout.log'
$stderrPath = Join-Path $testRoot 'semantic.stderr.log'
$harnessPath = Join-Path $testRoot 'failure-harness.ps1'

New-Item -ItemType Directory -Path $testRoot -Force | Out-Null
try {
    $contextSecret = 'context-secret-value'
    $connectorSecret = 'connector-secret-reference'
    @(
        'Semantic Core bootstrap failed: JENA_DOWNLOAD_REJECTED'
        'Database: postgresql://acceptance:url-only-password@127.0.0.1:5432/postgres'
        'Authorization: Bearer bearer-token-value'
        "PROJECTA_API_TRUSTED_CONTEXT_SECRET=$contextSecret"
        "secretReference=$connectorSecret"
    ) | Set-Content -LiteralPath $stdoutPath -Encoding utf8
    'password=inline-password' | Set-Content -LiteralPath $stderrPath -Encoding utf8

    $helperLiteral = "'" + $helperPath.Replace("'", "''") + "'"
    $stdoutLiteral = "'" + $stdoutPath.Replace("'", "''") + "'"
    $stderrLiteral = "'" + $stderrPath.Replace("'", "''") + "'"
    $contextSecretLiteral = "'" + $contextSecret.Replace("'", "''") + "'"
    $connectorSecretLiteral = "'" + $connectorSecret.Replace("'", "''") + "'"
    $harness = @'
. __HELPER_PATH__
try {
    throw 'Synthetic Native Semantic Core setup failure'
} finally {
    $diagnosticArguments = @{
        Name = 'Native Semantic Core'
        StandardOutputPath = __STDOUT_PATH__
        StandardErrorPath = __STDERR_PATH__
        SensitiveValues = @(__CONTEXT_SECRET__, __CONNECTOR_SECRET__)
    }
    Write-ProcessFailureDiagnostics @diagnosticArguments
}
'@
    $harness = $harness.Replace('__HELPER_PATH__', $helperLiteral)
    $harness = $harness.Replace('__STDOUT_PATH__', $stdoutLiteral)
    $harness = $harness.Replace('__STDERR_PATH__', $stderrLiteral)
    $harness = $harness.Replace('__CONTEXT_SECRET__', $contextSecretLiteral)
    $harness = $harness.Replace('__CONNECTOR_SECRET__', $connectorSecretLiteral)
    Set-Content -LiteralPath $harnessPath -Value $harness -Encoding utf8

    $pwsh = (Get-Command pwsh -ErrorAction Stop).Source
    $previousNativeErrorPreference = $PSNativeCommandUseErrorActionPreference
    $PSNativeCommandUseErrorActionPreference = $false
    try {
        $output = @(& $pwsh -NoProfile -File $harnessPath 2>&1)
        $exitCode = $LASTEXITCODE
    } finally {
        $PSNativeCommandUseErrorActionPreference = $previousNativeErrorPreference
    }

    $diagnostics = $output | Out-String
    if ($exitCode -eq 0) {
        throw 'Synthetic Semantic Core setup failure unexpectedly returned success.'
    }
    if (-not $diagnostics.Contains('JENA_DOWNLOAD_REJECTED')) {
        throw 'The failure diagnostics did not retain the setup cause.'
    }
    foreach ($secret in @($contextSecret, $connectorSecret, 'url-only-password', 'bearer-token-value', 'inline-password')) {
        if ($diagnostics.Contains($secret)) {
            throw 'Failure diagnostics exposed a seeded secret value.'
        }
    }
    if (-not $diagnostics.Contains('[REDACTED]')) {
        throw 'Failure diagnostics did not mark redacted values.'
    }
    $global:LASTEXITCODE = 0

    Write-Host 'Native Semantic Core failure diagnostics redact secrets and preserve nonzero failure.'
} finally {
    if (Test-Path -LiteralPath $testRoot) {
        Remove-Item -LiteralPath $testRoot -Recurse -Force
    }
}
