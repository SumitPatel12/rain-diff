# Run with pwsh -NoProfile -File skills/rain/tests/rain-watch.ps1.
$ErrorActionPreference = 'Stop'

# The watcher calls this file as its Rain executable. Check each request in order.
if ($args.Count) {
    $expected, $code, $response = $calls.Dequeue()
    if (($args -join ' ') -cne $expected) { throw "Expected $expected, got $args" }
    $response
    exit $code
}

function Test-Watch($steps, [hashtable]$options = @{}, $expectedExit = 0) {
    $calls = [Collections.Queue]::new($steps)
    $out = & "$PSScriptRoot/../rain-watch.ps1" -Session review @options 2>&1
    if ($LASTEXITCODE -ne $expectedExit -or $calls.Count -or "$out" -cne $steps[-1][2]) {
        throw "Unexpected exit $LASTEXITCODE with $($calls.Count) requests left. Got $out"
    }
}

$originalExe = $env:RAIN_EXE
try {
    $env:RAIN_EXE = $PSCommandPath
    $next = 'next --format json --session review'
    $watch = 'watch --for agent --kinds ask,submitted,brief-missing --since'
    $wait = '--timeout 60 --session review'
    $pending = '{"seq":5,"waiting":1,"items":[{"kind":"question","threadId":"a"}]}'
    $done = '{"seq":9,"events":[{"kind":"submitted"}],"gap":false}'
    $closed = 'Error: No Rain is open for session review (no review.lock)'

    Test-Watch @(,($next, 0, $pending))
    Test-Watch @(
        ($next, 2, '{"seq":0,"waiting":0,"items":[]}'),
        ("$watch 0 $wait", 0, $done)
    )
    Test-Watch @(
        ("$watch 0 $wait", 2, '{"seq":7,"events":[],"gap":false}'),
        ("$watch 7 $wait", 1, 'Error: Cannot connect to Rain server on port 1234. Is the server running?'),
        ("$watch 7 $wait", 0, $done)
    ) @{ Since = 0 }
    Test-Watch @(,("watch --for agent --kinds ask --since 5 $wait", 2, '{"seq":8,"events":[],"gap":true}')) @{ Since = 5; Kinds = 'ask' }
    Test-Watch @(
        ("$watch 30 $wait", 1, $closed),
        ($next, 0, $pending)
    ) @{ Since = 30 }
    Test-Watch @(,($next, 1, $closed) * 3) -expectedExit 3
    Test-Watch @(,($next, 2, 'error: unexpected argument')) -expectedExit 1
} finally {
    $env:RAIN_EXE = $originalExe
}
