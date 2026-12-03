function ConvertTo-RedactedDiagnosticText {
    param(
        [Parameter(Mandatory)]
        [string]$Text,
        [string[]]$SensitiveValues = @()
    )

    $safeText = $Text
    foreach ($value in @($SensitiveValues | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | Sort-Object -Property Length -Descending)) {
        $safeText = $safeText.Replace($value, "[REDACTED]")
    }

    $safeText = [regex]::Replace($safeText, '(?i)(authorization\s*:\s*)(?:basic|bearer)\s+\S+', '$1[REDACTED]')
    $safeText = [regex]::Replace($safeText, '(?i)\bbearer\s+\S+', 'Bearer [REDACTED]')
    $safeText = [regex]::Replace($safeText, '(?i)\b([a-z][a-z0-9+.-]*://)[^/\s@]+:[^/\s@]+@', '$1[REDACTED]@')
    return [regex]::Replace(
        $safeText,
        '(?i)(\b(?:password|secret|token|api[_-]?key)\b\s*[:=]\s*)[^,\s;]+',
        '$1[REDACTED]'
    )
}

function Write-ProcessFailureDiagnostics {
    param(
        [Parameter(Mandatory)]
        [string]$Name,
        [Parameter(Mandatory)]
        [string]$StandardOutputPath,
        [Parameter(Mandatory)]
        [string]$StandardErrorPath,
        [string[]]$SensitiveValues = @()
    )

    foreach ($stream in @(
        @{ Name = 'stdout'; Path = $StandardOutputPath },
        @{ Name = 'stderr'; Path = $StandardErrorPath }
    )) {
        if (-not (Test-Path -LiteralPath $stream.Path -PathType Leaf)) {
            continue
        }

        try {
            $lines = @(Get-Content -LiteralPath $stream.Path -Tail 80)
        } catch {
            Write-Host "Could not read $Name $($stream.Name) diagnostics."
            continue
        }
        if ($lines.Count -eq 0) {
            continue
        }

        $text = ConvertTo-RedactedDiagnosticText -Text ($lines -join [Environment]::NewLine) -SensitiveValues $SensitiveValues
        Write-Host "--- $Name $($stream.Name) (last $($lines.Count) lines, redacted) ---"
        Write-Host $text
    }
}
