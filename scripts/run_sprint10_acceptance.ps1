param(
    [int]$StartupTimeoutSeconds = 300
)

$ErrorActionPreference = "Stop"
$runner = Join-Path $PSScriptRoot "run_native_system_tests.ps1"
& (Get-Command pwsh -ErrorAction Stop).Source -NoProfile -File $runner -StartupTimeoutSeconds $StartupTimeoutSeconds
exit $LASTEXITCODE
