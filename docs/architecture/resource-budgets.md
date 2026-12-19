# Resource limits for long reviews

These defaults cover whole-file expansion, frame work, disposable files and tour progress.
Each window owns its reader pool and tour writer. Windows share the on-disk cache.
The limits are initial engineering choices. Revisit them with representative repositories,
particularly ones with long generated files and many short lines.

## Opening a whole file

[The reader](../../crates/rain-app/src/app/wholefile/reader.rs) charges one reservation
to a window from the first bytes read until installation and eventual release. Buffer
growth is charged before allocation. During decoding, the byte vector, retained string
and any temporary lossy UTF-8 conversion can coexist. Two sides succeed together. An
absent side of an added or deleted file costs nothing. Failure reading a required side
leaves the patch visible, reports the failure and allows another attempt.

| Limit | What it covers |
| --- | --- |
| 8 MiB per side | Raw bytes accepted from a commit, index or working tree through [copy_blob](../../crates/rain-git/src/repo.rs) |
| 32 MiB per file | Combined decoded text plus an allowance for line indexes |
| 128 MiB per window | Reservations held by readers, queued results and installed files, including decode work in progress |
| Four readers and 16 outstanding reads | One lazy pool per window, with pending requests deduplicated by file |

A line index holds two 32-bit offsets per line. The allowance rounds nonempty line
counts up to a power of two with a minimum of four entries and covers the main,
filtered and single-file views. These views share the text. The allowance can exceed
actual use. Peak process memory also depends on allocator behavior, patch contents,
layout rows, lexer state, other snapshots and Git subprocesses.

Folding a whole file releases its text across views. **Changes only** releases all
loaded context, including text held for individual gaps. Installing another diff
invalidates old requests even when a path and its index recur. Cancellation is
cooperative at read boundaries. A blocked OS read can still occupy a worker. The
window drops stale successes and errors. When space is tight the order in which
concurrent reads obtain space can affect which files open.

## Frame work

[App::poll](../../crates/rain-app/src/app/mod.rs) consumes at most 32 loader messages
per frame and requests another frame when the limit is reached. [Whole-file results](../../crates/rain-app/src/app/wholefile.rs)
use a separate channel. The window collects one group to amortize layout work, then
installs up to 16 files and 2 MiB of charged text and indexes per frame. A larger
file gets a frame of its own to guarantee progress. Remaining work wakes the window.
A slow member can delay its group. An individual layout, diff install or Git operation
has no time guarantee. Headless callers without a waker still complete synchronously.

## Disk retention

[Retention](../../crates/rain-app/src/app/retention.rs) runs on background threads at
window startup and after writes. It considers only regular files with recognized names
in the two directories below, relative to Rain's data directory. Newest modification
times win. Expired or oversized files go first. The scan keeps a bounded heap and
rechecks size and modification time before deleting. A scan with space for several
maximum-size pictures can defer the next scan for up to 16 writes.

| Directory | Maximum age | File count | Combined file lengths |
| --- | ---: | ---: | ---: |
| `avatars/` | 30 days | 512 | 32 MiB |
| `logs/answers/` | 14 days | 128 | 8 MiB |

These are best-effort limits. Concurrent processes, permissions and files changing
during a scan can defer cleanup. Legacy answer logs share a directory and overlapping
names with background window logs, so they stay in place. Session files, backups,
tours and cached login identity are outside both policies.

## Tour progress

[The tour writer](../../crates/rain-app/src/app/tour/save.rs) serializes and atomically
replaces the session's tour file off the UI thread. While one write runs, a newer
snapshot replaces the one waiting. A failed save wakes the window and retries after
250 ms, one second and four seconds unless a newer snapshot arrives. Recovery also
wakes the window. On close Rain stops accepting updates and joins the writer, so a
stalled filesystem can delay shutdown. A persistent failure remains visible and can
leave older progress on disk. A process crash can lose an unwritten update.

## Reproducing the checks

```sh
cargo test --locked -p rain-git --test repo
cargo test --locked -p rain-app --lib -- wholefile:: a_progress_flood retention:: tour::save:: --nocapture
```

The tests cover short writes, the exact input cap and one byte over, malformed UTF-8,
newline-heavy blobs, a small patch over large text, simultaneous reservations, filter
and reload changes, repeated cancellation, a progress message flood, filesystem links,
a file refreshed during eviction and a stalled tour writer. The writer test holds the
first write while submitting 10,000 updates and verifies the final JSON after shutdown.

## Measurements on Apple Silicon

These are local observations with Rust 1.99.1 in the unoptimized test profile,
with incremental compilation and debug symbols disabled. They measure the current
code paths. A release comparison would need controlled before and after runs.

| Fixture | Observed result |
| --- | --- |
| 40 small files | Three layouts and three re-keys for threaded expand-all |
| Two open files | One layout to fold both and release the text |
| Eight files with 6,001 lines per side | 5,737,864 charged bytes across four frames, two files per frame in both runs. The slowest install frames took 49.8 ms and 56.6 ms. |
| Generated L repository, 300 files | Threaded expand-all returned in 0.5 ms and finished opening 276 files in 2.95 s. The synchronous harness took 6.81 s. |
| Single line of two million characters | Installed folded in 52 ms, with one row |

The 2 MiB target limits incoming work. A frame can still exceed a 60 Hz display's
16.7 ms interval. Profiling index construction and layout in release builds is the
next step before changing the threshold. For the two optional large-file checks,
run the following with the generated L repository available.

```sh
RAIN_WHOLE_REPO="$PWD/fixtures/gen/l/repo" cargo test --locked -p rain-app --lib -- \
  --ignored --nocapture --test-threads=1 whole_file_timings a_one_line_file_of_two_megabytes_loads_and_installs
```

The workspace suite passed 1,320 tests with 29 ignored. After the final layout
and queue changes, 35 focused tests passed. Four of those also passed with native
filesystem notifications enabled. The two optional checks above passed separately.
