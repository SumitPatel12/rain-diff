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
filtered and single-file views. Readers compute line boundaries and maximum displayed
width before publishing a file. All three views share both the text and its immutable
index. We kept the previous three-index charge to preserve the existing admission
limit for very short lines. Peak process memory also depends on allocator behavior,
patch contents, layout rows, lexer state, other snapshots and Git subprocesses.

Folding a whole file releases its text across views. **Changes only** releases all
loaded context, including text held for individual gaps. Installing another diff
invalidates old requests even when a path and its index recur. Cancellation is
cooperative at read boundaries and before indexing. A blocked OS read can still occupy
a worker. The window drops stale successes and errors. When space is tight, the order
in which concurrent reads obtain space can affect which files open.

## Frame work

[App::poll](../../crates/rain-app/src/app/mod.rs) consumes at most 32 loader messages
per frame and requests another frame when the limit is reached. [Whole-file results](../../crates/rain-app/src/app/wholefile.rs)
use a separate channel. The window collects one group to amortize layout work, then
installs up to 16 files and 2 MiB of charged text and indexes per frame. A larger
file gets a frame of its own to guarantee progress. Remaining work wakes the window.
Completed groups install in file order so each update can keep the unchanged prefix
of the row list. A slow member can delay its group. An individual layout, diff install
or Git operation has no time guarantee. Headless callers without a waker still
complete synchronously.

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

## Earlier debug measurements on Apple Silicon

These are local observations with Rust 1.99.1 in the unoptimized test profile,
with incremental compilation and debug symbols disabled. These measurements
predate the release optimizations.

| Fixture | Observed result |
| --- | --- |
| 40 small files | Three layouts and three re-keys for threaded expand-all |
| Two open files | One layout to fold both and release the text |
| Eight files with 6,001 lines per side | 5,737,864 charged bytes across four frames, two files per frame in both runs. The slowest install frames took 49.8 ms and 56.6 ms. |
| Generated L repository, 300 files | Threaded expand-all returned in 0.5 ms and finished opening 276 files in 2.95 s. The synchronous harness took 6.81 s. |
| Single line of two million characters | Installed folded in 52 ms, with one row |

To repeat the two optional checks with the generated L repository available, run

```sh
RAIN_WHOLE_REPO="$PWD/fixtures/gen/l/repo" cargo test --locked -p rain-app --lib -- \
  --ignored --nocapture --test-threads=1 whole_file_timings a_one_line_file_of_two_megabytes_loads_and_installs
```

## Release frame profiling

Run the [frame probe](../../crates/rain-app/src/tests/wholefile/profile.rs) alone on
an idle machine. It opens a real Git diff through the threaded loader, requests all
eligible whole files, records each install and folds everything again. Each frame
tuple gives the number of new files, elapsed microseconds in `Runtime::frame`,
microseconds spent in `App::poll` within that frame and the resulting row count.
This includes layout and CPU drawing work. GPU submission, presentation and display
refresh are outside the measurement. Total opening time includes reading, indexing
and a 2 ms pause between polls.

```sh
RAIN_RUNS=5 RAIN_FRAME_LIMIT_US=16000 cargo test --locked --release -p rain-app --lib -- \
  --ignored --nocapture --test-threads=1 whole_file_frame_profile
```

The optional limit applies to submission, waiting frames, installs and folding.
Omit `RAIN_FRAME_LIMIT_US` to collect all timings even when a frame is slow.
Set `RAIN_PROFILE_SUBSET=1` to display a reversed subset of the backing diff.
Set `RAIN_WHOLE_REPO="$PWD/fixtures/gen/l/repo"` or the equivalent
`xl` path to use that repository's `HEAD~1..HEAD` instead of the synthetic inputs.

### What consumed frame time

The original eight-file debug spike peaked at 4.27 ms in release on `8432b84`.
Other inputs did miss the target in release. A small patch can hide megabytes of
unchanged text. When installation included calculating line boundaries and tab
or Unicode widths, the poll took up to 13.30 ms. Preparing the index on the reader
moves this work off the UI thread. Subsets reuse the same index, and installing
texts keeps the existing hunk pairing and side indexes.

With millions of short lines, the remaining cost came from rebuilding row tables
and asking for the height of every unmeasured row. Rain keeps all rows before the
first changed file. For lists with at least 65,536 rows and at most one taller row
per 256 rows, Rune starts with the normal line height and measures headers, notes
and gaps as they appear. Rain uses the same measured keys for scroll coordinates
across view changes. The scrollbar length can adjust as the reader visits new
headers. Denser or shorter lists keep per-row estimates.

A trial using an absolute cutoff of 256 headers still took up to 21.66 ms with
five large changes and 300 small additions in a reversed filter. That case is
included as `crowded` in the probe. The navigation test separately checks the
drawn cursor location after long jumps, resizes, folding and switching filters.

### Release comparison on Apple Silicon

The table shows main-view install times in milliseconds from the first complete
comparison. The optimized columns give the nearest-rank 95th percentile and
maximum. All builds used the same release profile and Rust 1.99.1. The older
`6555f25` grouped more files per install. The immediate baseline `8432b84`
introduced the memory and per-frame budgets. Both baselines used three openings
per stress case. For `eight`, L and XL the older build used one opening. The
older build kept texts after folding, so each of its openings used a fresh process.
The optimized build used five open/fold cycles per input in each view.

| Input | 6555f25 max | 8432b84 max | Optimized p95 | Optimized max |
| --- | ---: | ---: | ---: | ---: |
| Eight files, 6,001 lines per side | 5.10 | 4.27 | 3.67 | 3.78 |
| Tab-heavy, 8.1 MB per side | 19.95 | 17.35 | 3.67 | 3.67 |
| Multilingual with tabs and emoji, 6.7 MB per side | 18.70 | 17.40 | 3.46 | 3.46 |
| Four files, 499,999 lines per side | 46.26 | 25.50 | 5.45 | 6.74 |
| Five files, 524,281 lines per side | 50.38 | 26.16 | 6.40 | 8.15 |
| Twenty files, 131,061 lines per side | 39.71 | 33.26 | 5.84 | 6.28 |
| Five large changes and 300 additions | 40.49 | 28.88 | 5.04 | 5.45 |
| Generated L | 13.03 | 11.20 | 3.33 | 4.01 |
| Generated XL | 13.17 | 10.73 | 3.21 | 3.80 |

Both L and XL opened 276 eligible files. Expand-all skips added and deleted files
and patches exceeding 20,000 lines. XL's giant patches therefore did not exercise
the same path as the short-line stress cases, which change only one line per file.

For the 20-file case, 27 of 60 baseline install frames reached 16 ms. In the
first complete optimized run all 100 main-view installs were under budget.
Median total opening time fell from 489 ms to 243 ms. The older build finished
in 190 ms but missed the frame target on seven of nine installs. Keeping smaller
batches trades some throughput for shorter pauses and retains the memory limits.

The first complete run covered 840 install frames in both views combined, including
extra mixed-width and long-line inputs. The 95th percentile was 6.03 ms and the
maximum was 11.29 ms. The largest fold including its frame took 5.62 ms.
A second complete run with the strict 16 ms limit passed all 840 installs and
the submission, waiting and folding checks. Its install p95 was 7.23 ms and its
maximum was 12.28 ms.

An earlier strict attempt stopped after 135 install frames. The last of 20 files
took 16.71 ms with 0.16 ms in the poll. Other local build activity overlapped parts
of profiling, so the comparison includes scheduling noise. Across all three attempts
on the final build, 1,814 of 1,815 installs finished under 16 ms and p95 was
6.96 ms. These observations do not establish a worst-case bound.
