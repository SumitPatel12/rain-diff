# Rain under reload, agent retries and storage faults

The most important boundary is the change from the diff the reviewer saw to the next one.
A worker can finish while a verdict, a claim or another load is in flight. The window now
installs a completed candidate. Session mutations retain their own ordering under the shared
session lock. Both paths check assumptions again when they commit a result.

The [first study](long-running.md) describes the pinned TigerBeetle and Turso source trees,
benchmarks and event ring. The [independent review](independent-review.md) records potential
failures at `f80f2a7`. This pass revisited all 15 Rain crates, traced ownership across the
boundaries below and checked the hypotheses against the changes. It covers selected paths
in depth. It does not claim exhaustive verification of the repositories.

## Four experiments

| Experiment | Production change | Evidence and scope |
| --- | --- | --- |
| Reload and agent interaction | Keep one active load and one pending reload. Reconcile live pending questions on an event gap. Recheck thread and launcher ownership when starting and finishing a job. | [Question schedules](../../crates/rain-app/src/tests/ask.rs) exercise 32 histories with a fake launcher. The HTTP variant repeats each agent write using its original key. A separate job replies inside the completion callback. |
| Autosave failure | [The worker](../../crates/rain-comments/src/store.rs) reports failure and recovery, retries the latest state with three delays, and exposes `try_flush`. A flush or edit can trigger another attempt. | Injected errors before write, file sync and rename preserve the old session with no temporary file left behind. A blocked parent path and subsequent repair exercise real failure and recovery. No power was cut. |
| Resource limits | [Avatars](../../crates/rain-app/src/app/avatars.rs) have four lazy workers and 256 resident slots. Busy workers count until their results are consumed. A failed admission leaves the name eligible on the next draw. | A simulated 10,000-name burst admits four. A churn test exercises eviction. Each fetch accepts at most 512 KiB of input, a 256-pixel side and the first frame. Rune's decode limit is 4 MiB. These checks do not measure GPU memory or bound disk cache growth. |
| Retried operations | [One mutation path](../../crates/rain-server/src/mutation.rs) checks and records successful keyed requests inside the session lock. Disk I/O follows serialization. | [Socket tests](../../crates/rain-server/tests/idempotency.rs) include eight concurrent submissions, reloading a saved file into a fresh server, a blocked save, conflict, eviction and replay. See the [wire contract](../agent.md#retrying-http-writes). |

The original question harness failed on a lost follow-up and a duplicate launch. To reproduce
a schedule, keep the source revision and select its seed in `question_schedules`. Bits 0 and
2 insert reloads before and after the agent action. Bit 1 chooses which side of admission
overflows the ring. The top two bits choose silence, claim, reply or cancellation. The test
checks launch count and tracking at admission, the follow-up prompt, final message count and
terminal state after advancing the clock. The owner can recover queued and attached work.
A read-only window cannot infer ownership after a gap. Only the most recent in-flight
follow-up is kept in the local job. It does not survive process death.

[TigerBeetle's VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/aea893f0298328321d57015d84717082358c2d2d/docs/internals/vopr.md)
pairs simulated components with state checkers. [Turso's Whopper](https://github.com/tursodatabase/turso/tree/ee74adc048c56e0575723661cbcea23492455ad9/testing/concurrent-simulator)
controls concurrent participant schedules. Rain's small exhaustive matrix controls application
actions, selected time inputs and completion order. OS scheduling, socket transport, random IDs,
Git and wall timestamps remain real. The loopback run uses the same expected outcomes with
real handlers. Only tests link the server into the app.

## Rechecking the independent findings

| # | Result | How to challenge it |
| --- | --- | --- |
| 1 | Fixed the observed publication races. [Loading](../../crates/rain-app/src/load.rs) prepares anchors, repository targets, file lists and triage privately. [Installation](../../crates/rain-app/src/app/mod.rs) publishes these with the excerpt source and Brief checker under the session lock. | Stop after computing a new Git diff and verify that the old files, targets and triage remain. Inject an overview change before install. Try finishing an older view or a same-name reload. Concurrent note edits cause the stale reanchor to be skipped until another reconciliation. |
| 2 | The CLI reads after the server's ownership decision and before it serves requests. | Fail the initializer with the lock present and verify lock release. The existing two-window tests exercise the read-only path. |
| 3 | The writer preserves the damaged file, then atomically replaces it with valid backup bytes. | Read immediately after recovery, before another save. Backup creation still depends on hard links. |
| 4 | New tours live under `sessions/tours/`. The old `t.tour.json` path is also the legitimate path for session `t.tour`. | Write a sentinel session there while advancing a tour. Test the legacy shape separately against `--last` and session loading. A legacy sidecar occupying a session name is left in place. |
| 5 | The loader rejects duplicate resolved repository IDs before publishing. | Open two distinct Git checkouts each named `repo`. Clients must use distinct IDs or separate windows. Automatically renaming persisted keys would change existing references. |
| 6 | The attached reply wins over a late launcher result. | Inject an agent reply from `Job::try_wait` and verify a single answer. This protects state. It cannot undo external work already started by a command. |
| 7 | The window admits up to 64 pending requests before rejecting more navigation with 503. Close and reload each have a coalescing exception and are consumed during loading and errors. | Saturate the queue, send 1,000 repeated controls, or stall a loader while asking for reload repeatedly. |
| 8 | Confirmed a remaining memory risk. Whole-file text and failure messages now check their install generation. Disconnected batch workers stop at the next send. | A real two-commit fixture produced 13 diff lines including headers for 4,194,308 bytes of combined blob text. The 20,000-patch-line threshold cannot bound those bytes. See the next experiment below. |
| 9 | The [runner](../../crates/rain-ask/src/runner.rs) drains both pipes and rejects a partial answer over 1 MiB. It keeps 64 KiB of stderr plus a marker. | Synthetic readers test exactly the limit, limit plus one and excess stderr. The limits count raw input. UTF-8 conversion can increase size. Log file count remains unbounded. |
| 10 | Session mutation routes emit events while holding the session guard. Each cursor orders delivery within one process. | Four of ten valid two-writer schedules could previously invert event order given writer A mutated first. Concurrent Brief PUTs now check emitted versions. Events signal in-memory state. A restart still requires rereading state. |
| 11 | [Imports](../../crates/rain-comments/src/import.rs) index IDs and current and original path/anchor pairs at eight or more entries. The server stamps appended threads directly. | Compare 16, 32 and 64 distinct spans with one-at-a-time imports, move an anchor and replay. Many different comments on one position still share a candidate list. |
| 12 | One lock owns watch targets, results and pending reports. A fresh allocation identifies each install. Workers run Git outside the lock and compare identities on return. | Queue an edit, reinstall the identical target list and return an old report. Both the pending banner and stale cache mutation must be absent. |

### Performance and remaining tests

For an empty session and N distinct new positions, the old duplicate and first commit lookups
visited N² threads. At 1,250, 2,500 and 5,000 entries that is 1,562,500, 6,250,000 and
25,000,000 visits. With distinct anchors the new buckets are empty on insertion and stamping
visits each appended thread once. These are operation counts inferred from the loops. They
exclude hashing, file lookups, event generation and snapshot serialization. No latency or
frame-rate improvement is inferred from them.

1. **Budget retained whole-file bytes.** Charge in-flight, completed and installed texts
   against one per-window budget. Stream both Git blobs and working-tree files with a hard
   read limit. Include lossy decoding and line indexes. Distinguish a skipped file from a
   missing side. Test single expansion, expand-all, collapse, subsets, reload and cancellation
   at a tiny injected limit. A per-file cutoff alone leaves the total unbounded.
2. **Bound work per frame and disk growth.** [Whole-file batches](../../crates/rain-app/src/app/wholefile.rs)
   grow geometrically. The window still drains the loader channel to completion. Measure
   batch bytes and worst frame time before choosing a frame budget. Tour saves still spawn
   per update. Measure a stalled filesystem, then share autosave's coalescing discipline.
   Define retention separately for agent logs and the on-disk avatar cache.
3. **Extend the oracle.** Model multiple pending questions per thread and process restarts.
   Add generation-aware event cursors. A saved operation key expires after 128 newer keyed
   successes. That window is deliberately narrower than the durable business IDs in
   [TigerBeetle's submission protocol](https://docs.tigerbeetle.com/coding/reliable-transaction-submission/).
   Exercise restore from an older backup before promising stronger retry semantics.

The surrounding crates already use several useful limits. Syntax caps source bytes and the
diff view rejects old lexer epochs. Triage budgets whitespace comparisons. Tree materialization
and diagram row folding limit visible work. Overview diagram budgets include warnings, which
leave input allocation unrestricted. Git streaming, CLI subprocesses and the lab fixtures
deserve separate byte measurements. The application entry point and release tooling need no
database runtime to exercise these contracts.

### Running the checks

```sh
cargo test --locked -p rain-app replay_question_schedules
cargo test --locked -p rain-server --test idempotency
cargo test --locked -p rain-comments
cargo test --locked --workspace --no-fail-fast
cargo clippy --locked --workspace --all-targets -- -D warnings
```

The socket and watcher tests need loopback and native filesystem notifications. Live agent
credentials and external network services are unnecessary for the default suite.

On Apple Silicon macOS with Rust 1.99.1, the final workspace run passed 1,304 tests with
29 ignored. Both schedule variants, all nine retry and ordering integration tests and the
loopback inventory check passed. Formatting and Clippy passed. The macOS linker warned that
the app test binary exceeded its compact unwind table offset limit. This run used a temporary
target directory with incremental compilation and debug symbols disabled. It establishes
behavior under test and provides no new release timing data.
