# Independent review of long-running Rain sessions

[Follow-up verification and changes](adversarial-pass.md) track the status of each finding.

## What deserves attention first

Rain can preserve the order of file writes and still record a verdict for a diff that the
reviewer never saw. A lock also cannot protect a session read before the caller acquired it.
Start by defining when Rain publishes a diff and when it owns a session. Then put limits on
work that can accumulate while either transition stalls.

This review describes the **input revision `f80f2a7`** of `features/tigerstyle`. Later changes
on this branch may resolve findings. Use the function names and schedules below to verify
the current code. Paths start at `crates/`. I traced the CLI, native app, core state, comments,
Git, diff view, syntax worker, overview, answer runner and HTTP routes. I reviewed source and
test coverage and enumerated small models in memory. I did not run Rust, invoke a real agent,
or reproduce failures in a live window. The two enumerations below are model checks, not
measurements of failure rates.

| Priority | Finding | Evidence |
| --- | --- | --- |
| High | 1. The loader can publish a newer revision before the reviewer sees it | State transition reachable by source inspection |
| High | 2. Session loading precedes exclusive ownership | Source trace and two-opener model |
| High | 3. Backup recovery can leave the main session missing | Deterministic crash boundary |
| High | 4. Tour files and session files share a namespace | Exact filename collision |
| High | 5. Same-named checkouts can route a comment to the wrong file | Key collision across app subsystems |
| High | 6. An answer can arrive inside a launcher completion step | Legally interleaved calls, needs a gated job test |
| Medium | 7. Error-state windows cannot consume remote recovery commands | Deterministic phase guard |
| Medium | 8. Whole-file expansion bounds patch size instead of retained bytes | Source trace and size calculation |
| Medium | 9. Answer output has no byte limit | Source trace, actual cost depends on the configured command |
| Medium | 10. Event delivery can disagree with state transition order | Two-writer model, significance depends on API contract |
| Medium | 11. Large imports repeatedly scan the thread list while holding the session lock | Exact count for the specified input |
| Medium | 12. Late watch results can restore an obsolete reload banner | Source trace, duration depends on subsequent checks |

## Correctness across boundaries

### 1. Publish one completed diff generation

[Loader](../../crates/rain-app/src/load.rs) `load` at 259–311, 373–375 and 417–475 writes
diff files, triage, anchors and session repositories before sending `Msg::Done`.
[Reload](../../crates/rain-app/src/app/reload.rs) `reload_in_place` replaces the receiving
channel. A worker already executing still holds the same `Arc<Shared>`.

Three schedules expose different consequences.

1. Open Finish on commit A. Let the worker update shared repositories to B and pause before
   sending Done. [The dialog](../../crates/rain-app/src/app/review.rs) `record_round` checks
   the window's current target against its opening target, both A. Under the session mutex,
   [submit_review](../../crates/rain-comments/src/ops.rs) copies B into the round. A reviewer
   can approve B unseen. The existing `finish_refuses_after_a_reload_changed_the_sha` covers
   a completed install. It leaves this publication boundary untested.
2. Hold loader A before it copies the session for reanchoring. Complete and install B. Release
   A. Its detached receiver discards Done, but A can still replace B's repositories or compute
   anchors against A. The comments-version check protects concurrent edits relative to the copy
   A took. A can take that copy after B finished.
3. Let the loader read overview O1. Store O2 via HTTP. Then install O1. [App::install](../../crates/rain-app/src/app/mod.rs)
   takes the loader's overview and immediately acknowledges the latest shared overview version.
   [sync_session](../../crates/rain-app/src/app/session.rs) can now skip O2 indefinitely.

**Acceptance test.** Defer each completion with a gate and reorder it relative to submit, a
second reload and an overview PUT. At every step, assert that the visible diff, excerpt source,
triage, health targets and submitted round refer to the published generation. A stale completion
must leave all five untouched. Preserve HTTP edits made since loading began.

**Change.** Have workers compute candidate results. Give one owner the generation check and
publication step, including side effects. As an interim guard, compare the displayed repository
snapshot with live state inside the submission lock. Track an install generation for working and
staged reviews. [Git resolution](../../crates/rain-git/src/repo.rs) retains literal target names
for these, so a changed patch can have the same target. The [HTTP guard](../../crates/rain-server/src/routes/review.rs)
accepts any single matching target prefix. Keep compatibility while offering an exact
generation precondition for the entire review. A retry ID solves a different problem.

### 2. Claim the session before reading mutable state

[open_window](../../crates/rain-cli/src/launch.rs) reads the session at 392, prepares it, then
calls [start_with](../../crates/rain-server/src/lib.rs) at 411 to acquire the session lock.
Two openers can both pass the initial reuse probe before either owns the lock. Pause B after its
read. Let A acquire, append a comment, perform the final save and release. Now B acquires the
vacant lock, runs with old state, and overwrites A on its next save or clean shutdown.

I enumerated the four actions **read, acquire, write, release** in order per opener, with A
releasing before B acquires. Of the five possible placements of B's read, three precede A's
write. All three lose A's edit in this model. Both windows respect exclusive ownership during
every write. The normal live-lock reuse path and simultaneous-lock tests cannot rule this out.

**Change and test.** Separate claiming ownership from publishing a server ready for mutations.
Read and prepare the session under ownership. Alternatively, revalidate and reload after
acquisition before accepting requests. Gate B at the read boundary and verify A's comment
survives B's eventual close. Test both ordinary startup and explicit clean startup.

### 3. Keep recovery restartable through replacement

[SessionFile::load_or_backup](../../crates/rain-comments/src/store.rs) falls back on malformed
JSON. A missing main file is deliberately an empty session. [Startup recovery](../../crates/rain-cli/src/launch.rs)
moves an unreadable main file aside before saving the backup as the new main. Interrupt just
after the move, or make replacement fail and then exit. The next startup sees a missing file
and opens empty despite a good backup. A later sequence of normal saves can displace that backup.
If the move itself fails, continuing with normal backup rotation risks replacing the good
backup with the unreadable main.

**Change and test.** Preserve a copy of corrupt input, retain the last valid backup, then
atomically replace the main file without rotating the known-bad contents into the backup.
Fail each operation independently and reopen from the resulting directory. The old valid
review must remain discoverable. Keep the existing behavior for a genuinely deleted session.
A durable marker can distinguish interrupted recovery from deliberate deletion.

### 4. Separate tour storage from the session namespace

[SessionFile::path_in and sanitize](../../crates/rain-comments/src/store.rs) allow internal dots.
[Tour persistence](../../crates/rain-app/src/app/tour.rs) uses
`session_path.with_extension("tour.json")`. For `review`, this is the exact session path
of the legal ID `review.tour`. Their session locks have different paths. A saved tour can
overwrite the other review. Both structures deserialize with defaults, so receiving the wrong
document may look like empty state. Even with one session, [last_session](../../crates/rain-app/src/app/place.rs)
considers every JSON file. A newer tour can lead [open --last](../../crates/rain-cli/src/sessions.rs)
to request a nonexistent launch record for `review.tour`.

**Change and test.** Put tours in a separate directory. Recognize legacy tour files by schema,
preserve ambiguous files, and test both IDs alongside a tour newer than the main file.
Excluding every file ending in `.tour.json` would hide valid named sessions. Separately,
`save_tour` spawns one detached thread per save. Its sequence guard rejects late stale writes
within one instance, but outstanding work has no close barrier. A one-slot latest-value worker
with an explicit close flush would bound that backlog.

### 5. Distinguish checkout identity from a readable label

Open two repositories named `api`, one under `team-a`, another under `team-b`, each with
a changed `src/main.rs`. Give them different content. Without an overview, [load_repo](../../crates/rain-app/src/load.rs)
uses the leaf directory as ID. [display_path](../../crates/rain-core/src/diff.rs) produces
`api/src/main.rs` twice. [App::install](../../crates/rain-app/src/app/mod.rs) collects that key
into a map, while its excerpt callback scans for the first match. One index cannot represent
both files. The launch hash distinguishes two windows but cannot separate entries within one.
An overview can produce the same issue by mapping multiple names to one repository ID.

**Change and test.** Validate uniqueness before publishing any files. Reject ambiguous input
with both checkout paths and a remedy, or provide stable distinct repository aliases. Check
goto, import snapshots, triage, viewed marks and reload after reversing the launch order.
Existing sessions need an explicit mapping before a key migration.

### 6. Recheck live answer ownership at completion

In [ask.rs](../../crates/rain-app/src/app/ask.rs) the launcher step reads the local mirror
before `job.try_wait()`. The reference implementation of `finish` appends the launcher
message before checking which answer won. [record_answer](../../crates/rain-comments/src/ops.rs)
can preserve an earlier answer ID, but `reply` already pushed a second message. A late failure
can overwrite the new answer status too.

**Test.** Adapt [the fake job](../../crates/rain-app/src/tests/ask.rs) so its `try_wait`
mutates the same shared session, recording an attached reply or claim immediately before
returning success, failure or timeout. Assert one authoritative answer, no extra message and
no contradictory Answer event. Also try cancellation and a follow-up. The existing scenario
where the agent answers before the tick is an important control.

**Change.** Compare live thread state, owner and attempt identity in the same critical section
that posts a result. Publish a completion event only if that attempt committed. Avoid holding
the mutex while launching or waiting for an external process.

## Resource limits and API behavior

### 7. Admit only work the window can service

[Lifecycle routes](../../crates/rain-server/src/routes/lifecycle.rs) acknowledge reload and
close by appending to the [shared request vector](../../crates/rain-core/src/session.rs).
[App::poll](../../crates/rain-app/src/app/mod.rs) calls `apply_requests` only when ready.
Cause the first load to fail, correct the input, then request reload remotely. Neither reload
nor a subsequent close can run while the app remains in Error. During a slow load, completed
requests can accumulate without limit. The 32 HTTP worker slots return as soon as each request
is acknowledged. [apply_requests](../../crates/rain-app/src/app/remote.rs) drains the entire
vector and can start a loader for every queued reload in one frame.

**Change and test.** Service close and recovery in every phase. Coalesce repeated reloads,
reserve capacity for lifecycle actions, bound other queued work by count and bytes, and report
overload before acknowledging a command. Gate an initial load, admit a burst, then release it.
Assert a bounded number of loaders and work per frame, plus progress for the last accepted
navigation request. Keep command order where actions depend on earlier commands.

### 8. Bound the actual whole-file texts

[Expand all](../../crates/rain-app/src/app/wholefile.rs) skips files over 20,000
`f.lines` entries. Those are patch records. A single changed line in a 100 MiB tracked text
file can have only a few patch records. [read_texts](../../crates/rain-app/src/load.rs) reads
both sides through [blob](../../crates/rain-git/src/repo.rs). Four readers limit concurrency
within a batch. They place no ceiling on total retained bytes. Twenty such files have about
4,000 MiB of old and new text alone. This is a sizing example, not a measured allocation.
Collapse-all explicitly retains texts. The untracked-file budget and drawn-line cap apply to
other paths.

**Change and test.** Budget old and new bytes before allocation, cap streamed reads as well,
and track aggregate queued, installed and cached text. Evict collapsed unreferenced content.
Cancel stale readers when a reload supersedes their receiver. Test with a tiny injected budget
and a small patch over a relatively large text, then alternate expand, collapse and reload.

### 9. Bound stdout, stderr and retained logs separately

[The process runner](../../crates/rain-ask/src/runner.rs) reads each pipe into a growing
vector in `reader`, converts it to a string, and writes the complete stderr into a log. A
timeout and concurrency limit constrain duration and job count, not bytes produced per second.
The 200-character failure summary applies after capture. A verbose configured agent can exceed
the process memory budget. Successful stdout can also become a large persistent comment.

**Change and test.** Limit captured output with distinct policies. Treat oversized stdout as
a failed answer, cap stderr to a marked diagnostic sample and rotate old logs. Continue
draining pipes or terminate and reap the process tree on overflow. A bounded reader that stops
consuming can stall the writer. Test exact limit, limit plus one, simultaneous streams and
cancellation during excess output. A synthetic reader is sufficient for byte accounting.

### 10. Decide what event order promises

Two [brief PUTs](../../crates/rain-server/src/routes/brief.rs) can mutate in order 1, 2,
persist through ordered snapshots, then publish events for versions 2, 1. The session guard
is dropped before writing and publishing. The same pattern appears in overview and review.
I enumerated all ten interleavings preserving each writer's mutate → save → emit order and
requiring A to mutate before B. Four emit B before A. One minimal witness is A mutates,
A saves, B mutates, B saves, B emits, A emits. The newest snapshot still wins.

A sequence orders delivery today. This becomes a correctness issue if a consumer treats the
last event as the latest state. It is harmless for a consumer that treats events as hints
and rereads authoritative state. Across process restarts, the in-memory ring also starts at
zero. A cursor from a previous process can sit ahead of the new head without a gap signal.

**Change and test.** Specify the API contract. If order matters, assign a mutation revision
with the change and publish through an ordered queue after the appropriate durability boundary.
Otherwise document reconciliation and carry a process generation alongside cursors. Force the
witness above and restart after saving. Verify that clients do not regress or skip new work.

### 11. Count comparisons on the import path

[apply_inner](../../crates/rain-comments/src/import.rs) scans prior threads for each new
thread. [comment_imports](../../crates/rain-server/src/routes/compat.rs) then calls
[stamp_commit](../../crates/rain-comments/src/ops.rs) once per new ID. Its first lookup
scans from the start even if the thread has no snapshot. Both run with the session locked.
Starting empty, N distinct new threads require N(N−1)/2 duplicate probes plus N(N+1)/2
initial stamp lookups. At N = 5,000 this is 25 million thread visits before any second stamp
lookup. The request body limit does not prevent this workload.

**Change and test.** Build a per-batch ID and position index, update it as records arrive,
and stamp appended entries directly. Match current deduplication rules for original positions,
spans, repository prefixes and replies joining the newest thread. Compare a simple linear
reference against the indexed version, including replay and reordered replies. Gate probe
counts at 1×, 2× and 4× workload sizes before making latency claims.

### 12. Reject watch reports belonging to the previous diff

[Check::run](../../crates/rain-app/src/app/reload.rs) clones watched targets, calls Git, then
writes the result without checking which install owns the targets. `update_watched` clears
the checked and edited maps but leaves the pending `found` result. Pause an old HEAD check,
reload to the commit it found, then release it. The window can mark the freshly loaded diff
stale again. `Check::edits` rechecks its starting mark, which narrows the problem for edits.
A later successful check can correct the banner. The underlying review file remains intact.

**Change and test.** Tag pending watch results with the installed generation. Discard mismatches
when the UI consumes a result and when updating shared watch caches. Test both a stale result
already queued at installation and an old check returning after installation.

## Comparison and test strategy

[TigerStyle](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md) advocates
explicit bounds and assertions at both ends of a contract. The [message pool](https://github.com/tigerbeetle/tigerbeetle/blob/main/src/message_pool.zig)
accounts for several simultaneously live queues. Apply that reasoning to a Rain request from
admission to its last retained allocation. The syntax cache already evicts chunks, and
[move detection](../../crates/rain-core/src/moves.rs) has a candidate limit and comparison
budget. Use those local patterns for expansion and import.

[TigerBeetle's VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md)
illustrates replay via a seed and source revision. [Turso's simulator](https://github.com/tursodatabase/turso/blob/main/testing/simulator/README.md)
groups operations with properties to check, while its [concurrent simulator](https://github.com/tursodatabase/turso/blob/main/testing/concurrent-simulator/README.md)
addresses multi-participant schedules. For Rain, record **revision, seed, action index,
completion order and fault point**. Check invariants after every action. Run the smallest
failing history again against the real command queue and file operations in temporary storage.

Two useful negative controls are already present. The [loader](../../crates/rain-app/src/load.rs)
captures an edit mark *before* reading the patch, so an ordinary change during that read can
be detected on the next poll. [The syntax worker](../../crates/rain-diffview/src/lex.rs)
rejects results from an old epoch. Neither mechanism protects unrelated writes made directly
to the shared session. The recommended changes keep each invariant close to its actual owner.
