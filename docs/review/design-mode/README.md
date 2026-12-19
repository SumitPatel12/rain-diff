# How the Design Mode review was measured

[Scroll and selection](scroll/README.md) · [CPU and Metal follow-up](latency/README.md) · [After fixes](after.md) · [Report](../2026-12-design-mode.md) · [Git coverage](coverage.md) · [Timings](timings.md)

Only these write-ups are tracked. The probe sources, scripts and raw per-run output were not kept, so the pages describe how each number was produced without the means to rerun it.

Apple M3 Pro, 18 GiB, macOS 27.2.1. Separate clean Git archives, locked dependencies, native release profiles and each revision's own toolchain. The standalone release probes used rustc 1.99.1 with optimization level 3 and ThinLTO. Runs were serial, without simultaneous benchmark builds. Machine scheduling, frequency, ambient load and thermal conditions were uncontrolled.

## Rain

Each revision was built from its own clean Git archive in a fresh scratch directory, so instrumentation never touched tracked files. The timing code was appended to the app tests in those copies: an observer-cost test on both the base (a5a435c) and the feature revision (8ee06ac), then the wider audit tests on the feature revision. Each was built once with the release profile, locked and offline, and run three times with one test thread.

Each mode starts fresh on fixtures/m.patch at 1600 × 1000, scale 1, dark, smoothing off. Pointer starts at diff-col. Pin targets list-grip, comparison sets Alt directly after pinning, grid uses B, pause uses Space. Within each mode the same runtime takes stationary, move and wheel steps in order. The move pattern cycles x by 8 and y by 21 positions. Wheel input is −60 each step. All wheel runs moved 3,900 points over 65 steps. Exclude the first five of each workload from timings and counters. Elements are counted once per mode before measurement.

Time covers input, one frame with a simulated 1/60 second step, the explicit presentation observer and immediate reconciliation if requested. The baseline has an empty observer. No GPU, desktop event loop, queue drain after each step, real input latency or physical refresh measurement. Stationary steps force frames. They cannot establish idle CPU usage. Allocation calls include zeroed allocations and reallocations on the test thread. Observer totals exclude reconciliation. Timings use Instant truncated to microseconds, so zero can mean sub-microsecond. Sort 60 samples and take 1-based ranks 30 and 57, then the median of the three summaries for each field. No pooling. Fixed order and small samples limit tail estimates. Raw lines begin with repetition number. The pin probe prints the live and cached middle bytes and retention decision.

## Standalone probes

The row and syntax probes were standalone programs compiled at optimisation level 3 with ThinLTO against the feature archive's release libraries. The count, selector and QA probes were compiled against its debug libraries: debug builds give the structural counts, release builds the timings. The original debug counts came from Rain's already built pinned library.

Rows columns are original count, append µs, append bytes, selection µs, selection bytes. Five fresh 300 × 400 lists per size, 20 pt fixed rows. Settle, increment count and version with an instant transaction, run one frame, then select r(count−3) and run one frame. Check returned text outside timed section. Row selection includes building and dispatch. No claim that all time is search. Syntax columns are entry point, input length, µs, bytes and returned token count. One warm-up then five repetitions on a single ASCII line ending in newline. Both standalone allocators sum requested bytes including replacement buffers. They do not measure retained or peak memory. Atomic instrumentation is included in elapsed time.
