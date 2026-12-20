<#
.SYNOPSIS
Return pending work or wait as the attached agent for matching Rain events.
.PARAMETER Session
The session name used to open the window.
.PARAMETER Since
Resume from the seq returned for this window and filter. Omit it on first use
or after the window reopens to check pending work with Rain next.
.PARAMETER Kinds
Comma-separated event kinds for Rain watch. Keep a separate cursor for each filter.
.OUTPUTS
Exit 0 prints one JSON document from Rain next (items) or Rain watch (events).
Handle it, then pass its seq as -Since. If gap is true, run Rain next first
to recover missed work and resume from the sequence it returns.
Exit 1 reports a command failure. Exit 3 means the session has no running window.
.EXAMPLE
pwsh -NoProfile -File ./rain-watch.ps1 -Session review-ACME-1 -Since 41
Wait for the next matching event after sequence 41.
#>
param(
    [Parameter(Mandatory)] [string]$Session,
    [Nullable[uint64]]$Since,
    [string]$Kinds = 'ask,submitted,brief-missing'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

function Resolve-RainExe {
    if ($env:RAIN_EXE) { return $env:RAIN_EXE }
    $default = if ($IsWindows) { Join-Path $env:LOCALAPPDATA 'Programs\Rain\Rain.exe' } else { Join-Path $HOME '.local/bin/Rain' }
    if (Test-Path $default) { return $default }
    $onPath = Get-Command Rain -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($onPath) { return $onPath.Source }
    return $default
}
$rain = Resolve-RainExe
if (-not (Test-Path $rain)) { throw "Rain not found at $rain (set RAIN_EXE)" }

$retries = 0
while ($true) {
    $request = if ($null -eq $Since) {
        @('next', '--format', 'json')
    } else {
        @('watch', '--for', 'agent', '--kinds', $Kinds, '--since', $Since, '--timeout', '60')
    }
    $text = (& $rain @request --session $Session 2>&1) -join "`n"
    if ($LASTEXITCODE -eq 0) { Write-Output $text; exit 0 }

    # Rain returns 2 for an empty read. Argument errors also exit 2, with plain text.
    if ($LASTEXITCODE -eq 2 -and $text -match '^\s*\{') {
        $result = $text | ConvertFrom-Json
        if ($result.gap) { Write-Output $text; exit 0 }
        $Since = $result.seq
        $retries = 0
        continue
    }

    # A missing or stale lock can be brief while the window restarts.
    $closed = $text -match '^Error: (No Rain is open for session |Rain for session .+ is not running \(stale lock )'
    $transport = $text -match '^Error: (Cannot connect to Rain server|timeout:)'
    if ($retries -ge 2 -or -not ($closed -or $transport)) {
        Write-Error $text -ErrorAction Continue
        if ($closed) { exit 3 }
        exit 1
    }
    if ($closed) { $Since = $null }
    $retries++
    Start-Sleep -Milliseconds (250 * $retries)
}
