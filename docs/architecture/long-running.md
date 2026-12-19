# Long-running Rain sessions

A review window can idle for hours, wake for a burst of agent requests and then sit idle again.
The two questions worth asking at each boundary are how much work survives a stall and how a
reader knows it missed something. The first pass applied those questions to event delivery and autosave.
The [follow-up and adversarial checks](adversarial-pass.md) cover all four experiments below,
including the reload, agent, persistence and HTTP contracts.

## What changed

| Path | Before | After | Check |
| --- | --- | --- | --- |
| Caught-up event reader | Walk up to 500 old records | Index directly into the unread suffix | Linear reference log over four ring capacities |
| Long poll | Clone matches to decide whether to wake, then clone again to reply | Filter each new event once per poll and keep the resulting batch | Predicate count, real HTTP tests |
| Typed HTTP reply | Sample gap separately and materialize the response as a JSON value | Read head, events and gap together, serialize a typed response directly | Maximum cursor, filtered timeout, last match, rollover |
| Question processing | Read the head, lock again, discard anything newer | One filtered snapshot, followed by session sync | Existing question runtime tests |
| Slow autosave worker | Queue one message per change, timestamp it when consumed | Three producer timestamps and one channel slot shared by wakes and flushes | Stalled receiver, simulated time, real file tests |

### Cursor contract

In [rain-core](../../crates/rain-core/src/session.rs), each append assigns exactly one sequence
number. With head H and retained count N, the oldest valid resume cursor is H − N. A reader at that
cursor gets all N entries. An earlier cursor sees a gap. Clamp the input to [H − N, H] before
subtracting the floor. This avoids adding one to untrusted input, which previously overflowed for
the largest u64. Only the bounded offset is converted to a platform index.

The [typed route](../../crates/rain-server/src/routes/events.rs) returns the last match when
there is one. On timeout it returns the scanned head or the supplied cursor, whichever is later.
An event arriving after the snapshot is eligible on the next call. Keep one cursor per filter.
A gap is conservative across kinds. Recover with `rain next` as described in the
[agent guide](../agent.md). Session version and presence still have separate lifetimes and locks.
The legacy untyped route, session file format and existing Rust convenience methods remain available.

The wait loop advances a private cursor past rejected events, including on spurious wakes. A
heartbeat slice starts a new poll from the original cursor to preserve gap semantics. Predicates
must be stable, short and free of calls back into the ring. A 500-entry bound still permits large
JSON payloads. Selected payloads are cloned under the lock once. A future byte limit would need
explicit pagination and recovery semantics.

### Autosave contract

[The saver](../../crates/rain-comments/src/store.rs) timestamps edits when requested. A normal
edit is due one debounce after the latest edit, capped at five debounces from the first. A reading
place is due two seconds after its first change. The earlier deadline wins. Only the first change
of each class can bring the deadline forward. Further changes can wait for the worker to recheck it.

A full channel already holds a wake or a flush. A touch never waits for channel capacity. The
worker clears the claimed schedule before acquiring the session lock. No schedule lock spans
serialization, disk work or a blocking send. Changes during a write belong to the next batch.
Flush waits for acknowledgement. Disconnect drains pending work before the worker exits.
The deadline bounds scheduling delay while the worker is available. It cannot bound filesystem
latency. The follow-up adds bounded retry, a status notice and `try_flush()` for callers that need a result.

### Measurements

Apple Silicon macOS, Rust 1.99.1, release profile, baseline `fa3299d`. Five consecutive samples
per implementation, median per operation. The same [clock test](../../crates/rain-core/tests/event_cost.rs)
ran on both implementations. Populate a wrapped ring with 500 retained replies, each with a 1 KiB
body. Each sample reads a caught-up Ask filter 200,000 times and replays every entry 500 times.

| Core operation | Baseline median (range) | Branch median (range) |
| --- | ---: | ---: |
| Caught-up events_since | 147 ns (146–253) | 7 ns (7–26) |
| Full wait_events replay | 102.141 µs (101.102–111.806) | 51.837 µs (50.200–86.789) |

These timings exclude HTTP encoding, contention, the window and disk. The absolute idle saving
is small. The more useful result is that idle work no longer grows with retained history.
Use the deterministic tests for regression gates. Rerun clocks alone on the target machine.

```sh
cargo test --locked --release -p rain-core --test event_cost -- --ignored --nocapture
cargo test --locked -p rain-core --lib session::tests
cargo test --locked -p rain-comments --lib store::tests
cargo test --locked -p rain-comments --test formats
cargo test --locked -p rain-server --test routes_r3 typed_
```

## How TigerBeetle applies TigerStyle

This study indexed all 639 tracked files at [aea893f](https://github.com/tigerbeetle/tigerbeetle/tree/aea893f0298328321d57015d84717082358c2d2d)
and traced selected implementation paths. The source and documentation review did not run either
database or audit every line of the client bindings.

[TigerStyle](https://github.com/tigerbeetle/tigerbeetle/blob/aea893f0298328321d57015d84717082358c2d2d/docs/TIGER_STYLE.md)
orders design decisions around safety, performance and developer experience. Its useful discipline
is to describe the workload and failure model first, calculate resource limits, then make the
assumptions executable. [The architecture guide](https://github.com/tigerbeetle/tigerbeetle/blob/aea893f0298328321d57015d84717082358c2d2d/docs/ARCHITECTURE.md)
explains why the database specializes in high-contention writes.

| Layer | Where to look in the pinned tree | Design consequence |
| --- | --- | --- |
| Public operations | `src/tigerbeetle.zig`, `src/clients/c/tb_client/context.zig`, `src/vsr/multi_batch.zig` | Typed batches amortize framing and consensus. Independent batches retain boundaries. Explicitly linked operations share a failure outcome. |
| Admission and ordering | `src/message_pool.zig`, `src/vsr/replica.zig` under `on_request`, `src/vsr/client_sessions.zig` | Bound live requests. Reject invalid traffic before asserting internal role, sequence and pipeline invariants. |
| Replication | `src/vsr/journal.zig`, `src/vsr/replica.zig`, `src/state_machine.zig` | A primary orders prepares. A quorum establishes commitment. Replicas execute deterministically in order. Prefetch overlaps I/O with other work. |
| Storage | `src/lsm/forest.zig`, `groove.zig`, `compaction.zig`, `src/vsr/grid.zig` | Trees hold records and indexes. Pace compaction over beats. Immutable blocks and checkpoints permit recovery by replay. |
| Recovery | `src/vsr/grid_scrubber.zig`, `repair_budget.zig`, `sync.zig`, `superblock.zig` | Look for latent faults incrementally, budget repairs and provide state transfer when log history runs out. |
| Resource lifetime | `src/static_allocator.zig`, `src/stdx/ring_buffer.zig`, `src/lsm/scratch_memory.zig` | The replica transitions its allocator out of initialization. Pools and scratch ownership make steady-state memory explicit. |
| Runtime and operations | `src/stdx/io`, `src/storage.zig`, `src/trace.zig`, `src/multiversion.zig`, `src/cdc/runner.zig` | Separate I/O completion from ordered state transitions. Trace spans, upgrade handling and AMQP delivery have distinct responsibilities. |
| Delivery | `build.zig`, `src/scripts/ci.zig`, `release.zig`, `client_readmes.zig`, `src/docs_website` | Generate client examples and check documentation alongside release tooling. |

The [performance guide](https://docs.tigerbeetle.com/concepts/performance/) starts with API
shape. Keeping debit and credit in a single operation avoids application round trips while
holding locks. [Reliable submission](https://docs.tigerbeetle.com/coding/reliable-transaction-submission/)
uses a client-generated ID persisted before retry. [Linked events](https://docs.tigerbeetle.com/coding/linked-events/)
define atomic groups explicitly. For Rain, a timed-out comment POST is the equivalent retry problem.
A sequence cursor only orders reads. It cannot deduplicate a repeated write.

[Paired assertions](https://tigerbeetle.com/blog/2023-12-27-it-takes-two-to-contract/) check a fact
where it is produced and where another component relies on it. In Rain an external cursor can
legitimately be ahead of the head. Validate that case through normal control flow. Assert internal
contiguity at append and verify reader output against an independent model. Keep Rust's normal
index types, exhaustiveness checks, ownership and formatting. An assertion quota or a global
startup allocation for arbitrary user diffs would give poor guarantees for this workload.

### Website and developer experience

The [homepage](https://tigerbeetle.com/) organizes its claims around performance, consistency,
availability and durability, with installation and client links nearby. The
[documentation](https://docs.tigerbeetle.com/) separates a first run, concepts, integration,
operations and reference. The [simulator](https://sim.tigerbeetle.com/) makes failure behavior
explorable. The docs source uses restrained gray scales, high-contrast text and distinct link
and code colors. The generator reads Markdown and client READMEs, checks links and runs Vale.
Rain's equivalent entry points are a sample patch, the architecture explorer, measured budgets
and the agent protocol. Link concrete claims to their workload and the test that enforces them.
Keep the UI theme independent of the database's brand.

## Testing lessons from both databases

TigerBeetle's [VOPR](https://github.com/tigerbeetle/tigerbeetle/blob/aea893f0298328321d57015d84717082358c2d2d/docs/internals/vopr.md)
drives production replicas with simulated clocks, packets and storage. The seed and revision
identify a run. Cluster checkers observe invariants across failures and recovery. The separate
[Vortex harness](https://github.com/tigerbeetle/tigerbeetle/blob/aea893f0298328321d57015d84717082358c2d2d/src/vortex.zig)
runs real processes with injected faults. Smaller fuzzers target individual data structures and
protocols. Each layer can catch mistakes that another layer models away.

Turso's [account of its server architecture](https://turso.tech/blog/a-deep-look-into-our-new-massive-multitenant-architecture)
explains its early use of TigerStyle. The [Rust database](https://github.com/tursodatabase/turso/tree/ee74adc048c56e0575723661cbcea23492455ad9)
has its own harnesses. These are the parts most transferable to a native application.

| Rust source | What it exercises | Rain equivalent |
| --- | --- | --- |
| [MemoryYieldIO](https://github.com/tursodatabase/turso/blob/ee74adc048c56e0575723661cbcea23492455ad9/core/io/memory_yield.rs) | Defers memory-backed completions until the caller steps I/O, so the resume path runs | Test a loader or answer job that always yields once, then deliver a stale result after a reload |
| [Simulator](https://github.com/tursodatabase/turso/tree/ee74adc048c56e0575723661cbcea23492455ad9/testing/simulator) | Generated interaction plans, model properties, synthetic clock, fault hooks, saved cases and shrinking | Drive the real schedule with synthetic timestamps. Compare against a log that retains every edit |
| [Whopper](https://github.com/tursodatabase/turso/tree/ee74adc048c56e0575723661cbcea23492455ad9/testing/concurrent-simulator) | Seeded workloads vary concurrency and fault rates. Yield plans choose interleavings. Fixed regressions preserve failures | Vary reader lag, wakes, producer bursts and worker stalls. Retain small counterexamples as normal tests |
| [Conformance and differential testing](https://github.com/tursodatabase/turso/tree/ee74adc048c56e0575723661cbcea23492455ad9/testing) | Compare behavior with an independent implementation and known fixtures. Stress, fuzz and Antithesis suites cover other failure modes | Keep difit fixtures and real socket tests beside a simple independent event log |

### What runs in this branch

* The event model checks 2,001 successive heads at five cursors each, including the exact loss
  boundary, the last few entries and the maximum integer. It derives expected matches from
  sequence numbers without using the ring's indexing code.
* The autosave simulation drives the production deadline and claim methods for 32 seeds of
  4,096 actions each. Simulated time advances without sleeping. Edits, reading-place changes,
  delayed worker steps and flushes are compared with a separate log. A missing wake must never
  leave the worker asleep beyond the next deadline. Failures identify seed and step.
* A stalled receiver test sends 100,000 notifications, checks that one wake remains and forces
  a claim. Existing file tests cover real debounce, replacement ordering, backup, flush and exit.

These are deterministic component tests. The simulator does not control OS thread scheduling
or simulate disk loss. To reproduce a failure, rerun the corresponding test at the same revision,
restrict the seed loop to the failing seed and stop after the reported step. Reduce that sequence
to a regression before changing the implementation.

## Where Rain already fits and the four follow-up experiments

Rain's [decision record](../decisions.md) keeps the window as the owner of view state.
The CLI and loopback server operate on a shared session. Git supplies the diff, triage and tree
code organize it, and the diff view materializes visible rows. Syntax work uses 128-line chunks,
a 512-chunk cache, eight queued jobs and epochs that discard stale answers. The server already
limits requests in flight to 32. The edit watcher accepts explicit time, and the answer runtime
has a fake launcher. [Performance budgets](../perf.md) separate deterministic work counts from
release timings and manual frame measurements. These are good places to extend the existing design.

| Priority | Exposure at f80f2a7 | Experiment and acceptance condition |
| --- | --- | --- |
| 1 | A question event can expire before the UI consumes it. Blindly re-asking can launch a duplicate or violate read-only ownership. | Pause the consumer, overflow the ring, then reconcile pending questions against session state. Require exactly one launch per owned question and no launch for another window's work. Give follow-ups stable identities first. |
| 2 | Autosave failures only reach stderr. A flush acknowledgement says the attempt ended. | Inject write, sync and rename failures separately. Test that a prior valid file remains readable and that retrying a stale snapshot cannot replace a newer one. Surface failure to the caller before adding bounded retry. |
| 3 | Avatar misses start one thread per login and retain slots. The loader drains all available messages at frame start. | Measure peak live fetches, decoded image bytes and frame cost during a large import. Try a bounded pool with visible-author priority. Prove that a full queue leaves work retryable and completion still wakes the window. |
| 4 | Retried agent mutations can repeat effects. | Persist a caller-supplied operation ID and result together with the mutation. Simulate a lost reply and process restart. Reject reuse with a different body. Define retention and compatibility before changing the wire format. |

The follow-up drives the question spawner, reload and event cursor together and replays the
same schedules with loopback HTTP imports, claims and replies. Distributed consensus, direct disk
I/O, a database migration and a custom async runtime would add failure modes to this single-window
workload without addressing these measured costs.
