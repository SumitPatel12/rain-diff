# Rain skill for Claude Code

A [Claude Code](https://docs.claude.com/en/docs/claude-code) skill that drives Rain from an agent: it opens
one Rain window over every repo of a story or review, loads comment drafts, a verify checklist and an
overview, stays attached while you review so your questions get answered live, then reads your verdicts
and replies back into the calling flow.

This folder is a template. Copy it, then adapt the parts listed under [Adapt it](#adapt-it).

| File | What |
|---|---|
| `SKILL.md` | The skill: open / live loop / readback / fix loop / rules |
| `rain-story.ps1` | Open a session over one or more repos, read every thread back, close it |
| `rain-watch.ps1` | Wait as the attached agent until the user asks a question or finishes the review |
| `install-rain.ps1` | Build Rain from a checkout and install the binary where the scripts look for it |
| `references/overview-guide.md` | How to write the overview document behind Rain's Map |

The full CLI and HTTP API is in [`docs/agent.md`](../../docs/agent.md).

## Requirements

- PowerShell 7+ (`pwsh`) on `PATH`
- git
- Rain, either built from this repo (needs the Rust toolchain in `rust-toolchain.toml`) or an existing binary

## Install

1. From the root of the Rain checkout, copy the skill into your Claude Code skills folder.
   ```powershell
   Copy-Item -Recurse ./skills/rain ~/.claude/skills/rain
   ```
   The `docs/agent.md` and `fixtures/` links in the copied files point back into the Rain repo; they
   resolve when you read the files here.
2. Install Rain where the scripts look for it:
   ```powershell
   pwsh ~/.claude/skills/rain/install-rain.ps1 -Repo .
   ```
   It builds `cargo build --release -p rain` into `<repo>/target` (or `-TargetDir`) and copies the binary to
   `%LOCALAPPDATA%\Programs\Rain\Rain.exe` on Windows or `~/.local/bin/Rain` elsewhere (or `-InstallDir`),
   with an `installed-from.txt` beside it. It refuses while an installed Rain window is open. `-From <file>`
   installs an existing build instead.
   Or skip it and set `RAIN_EXE` to a Rain binary you already have.

## Test a checkout without installing it

From the Rain checkout, build the release with the optional inspector. The installed
release keeps its usual settings. This shell example opens the latest commit against
its first parent. Set the two revisions to the endpoints you want to compare.

```sh
cargo build --locked --release -p rain --bin Rain --features design-mode
export RAIN_EXE="$PWD/target/release/Rain"
head=$(git rev-parse HEAD)
base=$(git rev-parse HEAD^1)
git rev-list --count "$base..$head"
RAIN_TIMINGS=1 "$RAIN_EXE" open "$head" "$base" --repo . --session review-local
```

Choose a fresh session name for a new measurement. Reusing a running window skips startup.
Leave the command in the foreground to see timings on standard error. Rain reports loader
time, time from installing the diff to drawing it, and time from starting the UI to that
frame. Loading and window creation overlap. For an unattended launch, omit `RAIN_TIMINGS=1`
and add `--background`. Use `--overview <file>` to include a validated Map.

For [startup comparisons](../../docs/perf.md#comparing-startup), match the saved window
and sidebar sizes and check the layout and row count. Leave off Rune flags such as
`--size` and `--theme` so Git starts while the window opens.

In PowerShell set `$env:RAIN_EXE` to the built binary (`target/release/Rain.exe` on
Windows) and `$env:RAIN_TIMINGS = '1'`, then run
`& $env:RAIN_EXE open HEAD HEAD^1 --repo . --session review-local`.
Press **Cmd+Option+I** on macOS or **Ctrl+Alt+I** elsewhere to toggle
[Design Mode](../../docs/design-mode.md). For PNG previews see the
[overview guide](references/overview-guide.md). The helper tests run without a window.

```sh
pwsh -NoProfile -File skills/rain/tests/rain-story.ps1
pwsh -NoProfile -File skills/rain/tests/rain-watch.ps1
```

## Configuration

| Variable | Used by | Meaning |
|---|---|---|
| `RAIN_EXE` | all scripts | Path to the Rain binary. Default: `%LOCALAPPDATA%\Programs\Rain\Rain.exe` on Windows, `~/.local/bin/Rain` elsewhere, then `Rain` on `PATH`. Set it on macOS/Linux or for a custom location. |
| `RAIN_REPO` | `install-rain.ps1` | The Rain checkout to build (or pass `-Repo`). |
| `RAIN_REPOS_ROOT` | `rain-story.ps1` | The folder whose child git repos `-Key` scans (or pass `-Root`; default the current folder). |

## Adapt it

- **Session naming.** Sessions are `<flow>-<KEY>` (`review-PROJ-123`, `implement-PROJ-123`) so two flows never
  share a window. Use whatever key your tracker gives you.
- **Base branch.** Each checkout resolves its local `origin/HEAD`, so a story can span repositories
  with different default branches. If a checkout lacks that ref, pass `-Base <revision>` valid in
  each repository. For a merge at `HEAD`, use `-Target HEAD -Base HEAD^1` to see the whole merge.
- **Repo discovery.** `-Key` opens every git repo directly under `-Root` whose checked-out branch contains the
  key. If your repos live elsewhere or your branches don't carry the key, pass `-Repos <path>,<path>`, or
  change the discovery block in `rain-story.ps1`.
- **Overview guide.** `references/overview-guide.md` uses a made-up `api` / `web` / `mobile` product. Replace
  the lanes, the generated-file ignore table and the critical-domain list (§5, §5a) with your own so risk
  ratings match your codebase.
- **Hand-offs.** `SKILL.md`'s description lists the phrases that trigger it. If you have review or implement
  skills of your own, have them call this skill at their review hand-off.
