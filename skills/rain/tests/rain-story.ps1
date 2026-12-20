# Run with pwsh -NoProfile -File skills/rain/tests/rain-story.ps1.
# Git resolves real local refs. A stand-in for Rain records the launch without opening a window.
$ErrorActionPreference = 'Stop'
$story = Join-Path $PSScriptRoot '../rain-story.ps1'
$root = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid())
$originalExe = $env:RAIN_EXE
try {
    New-Item -ItemType Directory $root | Out-Null
    $env:RAIN_EXE = Join-Path $root 'Rain.ps1'
    @'
if ($args[0] -eq 'open') {
    $args | Set-Content (Join-Path $PSScriptRoot 'args.txt')
    '{"port":1234,"pid":42}'
} else {
    '{"repos":["api","web"]}'
}
exit 0
'@ | Set-Content $env:RAIN_EXE
    $api = Join-Path $root 'api'
    $web = Join-Path $root 'web'
    foreach ($repo in $api, $web) {
        git init -q $repo
        git -C $repo -c user.name=Test -c user.email=test@example.org commit -q --no-gpg-sign --allow-empty -m baseline
        $branch = if ($repo -eq $api) { 'master' } else { 'develop' }
        git -C $repo update-ref "refs/remotes/origin/$branch" HEAD
        git -C $repo symbolic-ref refs/remotes/origin/HEAD "refs/remotes/origin/$branch"
    }
    $open = @{ Mode = 'open'; Session = 'story'; Repos = @($api, $web) }
    $record = Join-Path $root 'args.txt'
    & $story @open | Out-Null
    $launch = Get-Content $record
    if (($launch[1..3] -join ' ') -cne 'HEAD refs/remotes/origin/HEAD --merge-base') {
        throw "Expected a per-repository base, got $launch"
    }

    git -C $web symbolic-ref --delete refs/remotes/origin/HEAD
    try {
        & $story @open | Out-Null
        throw 'Expected a missing default branch error'
    } catch {
        if ($_ -notmatch 'web.*-Base') { throw }
    }

    & $story @open -Base HEAD~2 -Target HEAD~1 | Out-Null
    $launch = Get-Content $record
    if (($launch[1..3] -join ' ') -cne 'HEAD~1 HEAD~2 --merge-base') { throw "Wrong explicit range in $launch" }

    & $story @open -Uncommitted | Out-Null
    $launch = Get-Content $record
    if (($launch[1..3] -join ' ') -cne '. --include-untracked --repo') { throw "Wrong worktree range in $launch" }
} finally {
    $env:RAIN_EXE = $originalExe
    Remove-Item -LiteralPath $root -Recurse -Force
}
