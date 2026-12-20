---
name: rain
description: Open a change in Rain (a native desktop code-review app) — one window over every repo of a story or review — pre-loaded with comment drafts, a verify checklist and an overview, stay attached while the user reviews so their questions get answered live, then read their verdicts and replies back. Use when the user says "open the diff in Rain", "review in Rain", "open it in Rain", "load the comments", "read my Rain comments", "close Rain", and whenever a review or implement flow reaches its hand-off to a human reviewer.
---

# Rain

Rain is a desktop diff reviewer. A flow hands it a diff plus comment drafts, the user reviews in the window (agree, dismiss, defer, reply, ask a question, Finish review), and the flow reads the result back. Full API, every CLI flag and HTTP route: the Rain repo's [`docs/agent.md`](../../docs/agent.md) — read the section you need instead of guessing a flag.

## Quickstart for agents

Never hand over a bare diff: in order, `open` → `brief set` (plain language, core logic, how, a tour; docs §4) → `brief check` until it exits 0 (fix and set again) → `overview validate` until it exits 0 (then pass it with `-Overview` or `overview set`) → the watcher below. While the window has no brief, `rain open --background` prints `next: send a brief …` on stderr; a `brief-missing` event means the same.

**Unsure what you owe the reviewer? Run `& $r next --session <s>` first.** One read-only call lists everything waiting on you, in the order to take it up: `question` (claim it, then answer), `reply` (the reviewer had the last word), `claimed` (you claimed it and never replied), `verdict` (a finished round you have not answered), `brief` (missing or stale). Each thread line carries `[id <threadId>]` for `comment claim` / `comment reply` / `comment set-state`, where it sits and the reviewer's last text. Exit 0 = something waits, exit 2 = `nothing waiting`. Use it when you attach to a session that already has history, after your context was compacted, after a `"gap": true`, and before you tell the user you are done. `--format json` gives the same list plus `seq`, the value to pass to the watcher as `-Since` (docs §6.4).

## Configuration

- **`RAIN_EXE`** — path to the Rain binary. Default on Windows: `%LOCALAPPDATA%\Programs\Rain\Rain.exe` (where `install-rain.ps1` puts it). On macOS/Linux set `RAIN_EXE` (the installer's default there is `~/.local/bin/Rain`, which the scripts also try). Below, `$r` is that path.
- **`RAIN_REPO`** — a Rain checkout, used only by `install-rain.ps1`.
- **`RAIN_REPOS_ROOT`** — the folder whose child repos `rain-story.ps1 -Key` scans (or pass `-Root`).
- **Update Rain** after its main branch moves: `pwsh <skill dir>/install-rain.ps1 -Repo <rain checkout>` (builds, installs; refuses while an installed window is open). Don't run it unasked; if `installed-from.txt` beside the binary is behind the Rain checkout's `git log -1`, mention it once.
- Scripts need PowerShell 7+ (`pwsh`) and git.

## Sessions

**Session = `<flow>-<KEY>`** (`review-PROJ-123`, `implement-PROJ-123`). Every call takes `--session`; one session is one window, so two flows never read or close each other's. Reuse a session name only for the same repo set.

## Open, read back and close with `rain-story.ps1`

`<skill dir>` below is where this skill lives (for example `~/.claude/skills/rain`).

| Mode | Command | Does |
|---|---|---|
| open | `& <skill dir>/rain-story.ps1 -Mode open -Session <s> -Key <KEY> [-Root <folder>] [-Base <revision>] [-Target <revision>] [-CommentsDir <dir>] [-Overview <abs path>]` | Open one window for the repositories under `-Root` whose current branch contains the key. Import drafts from `<CommentsDir>/<repo-folder>.json` for each repository. |
| open (explicit) | `-Repos <path>,<path>` instead of `-Key` | Worktrees, review clones, repos on a branch without the key. |
| open (uncommitted) | add `-Uncommitted` | Target `.` with untracked files. |
| get | `-Mode get -Session <s> -OutDir <dir>` | Writes `<dir>/rain-comments.json`: every thread in **every** state, so you see what the user dropped. |
| close | `-Mode close -Session <s>` | Saves and closes that session's window only. Never close a session you didn't open. |

**Choose the range.** Each repository compares `-Target` (default `HEAD`) with its merge base with `-Base` (default the local `origin/HEAD`). Pass `-Base` explicitly if a checkout lacks that ref or tracks a different branch. After a merge, use `-Target <merge-sha> -Base <first-parent-sha>` to review the whole merge. For two exact endpoints use `& $r open <head> <base> --repo <dir> --session <s> --background`. Check the range with `git rev-list --count <base>..<head>` when the number of commits matters.

The helper reports whether it opened or reused a window, its process ID and the repository IDs. Reopening skips duplicate drafts. A `read-only` warning means another window owns the session. Continue using `--session` and close only the extra window with `& $r close --port <its port>`. Tell the user once when the review is ready.

**Comment files** — `<CommentsDir>/<repo-folder>.json`, a JSON array:
`{"type":"thread","filePath":"<repo-relative>","position":{"side":"new","line":N | {"start":a,"end":b}},"body":"…"}`
- `side:"old"` only for lines that exist only on the deleted side.
- Start each body with the finding ID and label — `F3 issue (blocking): …`. Rain reads the label as the thread's kind and blocking flag, and the ID maps the readback to your finding.
- Optional: `"kind"` (`issue|suggestion|nit|question|praise|comment`), `"blocking"`; file-level or whole-change findings via `target` (docs §5.1).
- Never put secrets or credentials in a body.

**Overview prose.** Write each opening paragraph so it stands on its own. Use `## Plain language` to describe what changes for the reader or system in about 25–50 words. Use `## Core logic` to explain the mechanism in about 30–60 words. Include one essential caveat where it matters. Read the warnings even on success. Spell out the behavior behind labels like `AC1` and `F01`. Use code spans for real identifiers and file references such as `VoucherService.cs:27-31`. Keep the evidence, implementation steps and verification in the detailed sections.

**Verify checklist.** When there are manual checks, add a Verify section to the same Brief. Sending a separate checklist with `brief set` replaces the rest of the document. Use one action and its expected result per item.

```markdown
## Verify by hand
- Try to add a voucher of 0. A message says "Amount must be positive".
- Add a voucher of 10. The account total rises by 10 after a reload.
```

Send the full Brief with `& $r brief set '<abs path>.md' --session <s>` after `open`. Rain saves the reviewer’s ticks and edits in the session. Later updates keep those edits. Read the current checklist in `verify.items[]` with `& $r brief get --session <s>` (docs §4.2). Ticks stay out of comment readback.

**Intent notes** are optional. Before adding a line note or an Overview note, check the code, source comments, review threads and existing notes. Only add a supported explanation the reader would otherwise miss, such as a hidden compatibility constraint or a failure prevented by the order of operations. Skip repetition and guesses. See [the examples](references/overview-guide.md#5b-intent-notes).

**Overview graph.** Follow the [Overview guide](references/overview-guide.md). Validate with `& $r overview validate <abs path>` and fix any issues reported on exit 1. Pass the file with `-Overview` or `overview set`. The graph powers the Map, per-file risk and intent notes. Match each repo ID to its folder using `repos[].dir`. Include a compact graph view that explains one part of the change for the inline preview. Add a `diagrams` block for animated Map views (guide §7a). Usually include a tour and choose other diagrams when they add useful context. Keep graph data out of comment readback.

## Stay attached while the user reviews (live loop)

Right after opening, start the watcher **in the background** (`run_in_background`):
`pwsh -NoProfile -File <skill dir>/rain-watch.ps1 -Session <s>`
It holds `rain watch --for agent`, so the window shows the agent as attached, and exits only when something needs you:
- **exit 0** — JSON events. For each:
  - `ask` (`data.threadId`, `data.question`, `data.filePath`, `data.excerpt`): the user asked a question and expects an answer now.
    - **Claim it at once**, before reading any code: `& $r comment claim --session <s> --thread <threadId>`. A claimed question is yours: `claude -p` stays off it until you reply (up to `ask.timeoutSec`, 120 s), even while your watcher is down. For the one you answer yourself, also `& $r presence working --on <threadId> --session <s>`.
    - Main thread free: answer it. Read the code it points at, then `& $r comment reply --session <s> --thread <threadId> --body '…'` — ≤150 words, cite `path:line`, say when the answer isn't in the code you read. Don't edit files to answer. Without an id, `comment reply` and `comment resolve` take `--file <repo>/<path> --line N` (or `--lines a-b`), or `--file <path> --repo <id>`; in a one-repo session the bare `<path>` works too (docs §5.4).
    - Main thread busy with another question, or several asks in one batch: spawn one helper agent per extra question, in the background, with a self-contained brief: the question, `threadId`, file and excerpt, the session name, the review's intent, and a summary of anything already discussed. Each helper claims its thread, reads the code and replies with `comment reply --thread <id>`.
    - Restart the watcher straight away, so you never stop listening. `& $r presence idle --session <s>` once every answer is posted.
    - `claude -p` is only the fallback, for a question nobody claims within `ask.handoffSec` (20 s) or nobody answers within `ask.timeoutSec`. If you answer one it is running, it stops and your answer stands. If the thread already shows `answer.by: launcher` with a status other than `failed`, skip it.
    - No `threadId` and `data.request: "brief"`: the user pressed *Ask the agent to write one* on the Overview. Write the Brief (Plain language, Core logic, How and Verify as above; docs §4; "How it works" needs `### Step` headings or `brief set` rejects it) and `& $r brief set '<abs path>' --session <s>`; no reply.
  - `brief-missing`: you have been attached about 2 minutes and no brief is set (sent once). Write the Brief now and `& $r brief set '<abs path>' --session <s>`, then `brief check` until clean; no reply.
  - `submitted` (`data.verdict`): the user pressed Finish review. Treat it as "done" — go to readback.
  - `"gap": true`: events fell off Rain's ring while you weren't watching; run `& $r next --session <s>` and handle what it lists before going on.
  Then restart the watcher with `-Since <seq>` from the output.
- **exit 3** — the window closed. Do the readback if you haven't (`get` fails once the window is gone; ask the user to reopen with the same `-Session`, which restores their threads).
- The user saying "done" in chat also ends the review. Stop the background watcher you started (its shell id) when the loop ends.
- If the watcher was down for a while (you were busy, or it was never started), `& $r next --session <s>` shows the questions and replies that arrived meanwhile; handle them, then start the watcher again.

If you aren't attached, Rain answers questions itself after 20 s with a local `claude -p` (after the user allows it once), so a gap in the loop is never fatal.

## Readback — merge into the calling flow's artifact

Read `rain-comments.json` (`{"version","threads":[…]}`). Per thread: `messages[0]` is the original, later messages are replies; `repo` names the repo in a multi-repo window; `filePath` is repo-relative. To read one repo's threads yourself, `& $r comment get --session <s> --format json --all --repo <id>`; in a one-repo window that also lists the threads the user started there (their `repo` is empty).

| The user did | Thread shows | Means |
|---|---|---|
| Agree (`a`) | `disposition: "agree"` | Keep as drafted. |
| Dismiss (`x`) | `disposition: "dismiss"` and/or `state: "dismissed"` (`dismissReason`) | Drop the finding; record the reason. |
| Ask (`?` on a draft) | `disposition: "ask"`, a question reply | Answer it (live loop); then keep the draft unless the user says otherwise. |
| Resolve | `state: "resolved"` | Drop the finding. |
| Defer (`d`) | `disposition: "defer"` | Not decided — ask the user. |
| Reply | extra `messages` by `author` other than `claude` | Instructions to apply (reword, fix, explain). |
| New thread | a thread whose `messages[0].author` isn't `claude` | A new item. |
| Nothing | no disposition, `state` absent (open) | Keep as drafted. |

Show the merged result as a short table and confirm before acting on it.

## After a fix (fix loops)

Commit, then for each thread the commit addresses: `& $r comment set-state <id> addressed --sha <short sha> --session <s>`, then `& $r reload --session <s>`. The window re-runs the diff in place, re-anchors threads, and the user confirms or reopens each "Addressed?" one. Never resolve the user's threads yourself.

## Rules
- The repo set comes from the story's branches (or the repos the review was given), never from "repos touched this session".
- Close the window when the calling flow ends, unless the user wants it kept.
- If `open` throws (Rain missing, git error), say so in one line and fall back to the calling flow's in-chat table. Never block the flow on Rain.
