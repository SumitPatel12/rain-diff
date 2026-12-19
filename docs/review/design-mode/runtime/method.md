# How the runtime comparison was measured

The phase timings came from two disposable archives: Rain a5a435c with Rune abad227d9, and Rain d43664b with Rune 45cd49915, each built with its own Rain revision's toolchain (1.95.0 and 1.99.1). Nested timers were added to both copies, the app library was built in release mode, and a timed probe was compiled against it and run once per archive.

Only the first PHASE after each CASE was kept. Diagnostic times include timer overhead. The CASE write occurs between update and frame, so the instrumented whole-step times were discarded. The virtual measurement column is a sub-scope of other commit work.

The clean timings used fresh Rain archives with their own unmodified manifests and git dependencies. For each archive the row, control and count probes were compiled with the matching Rust version.

The row comparison ran three executables named main, latest (pre-change) and reuse. Each of 12 rotations uses five fresh lists per size per executable, with alternating order. The reported value is the median within each process, then across processes. The controls use 100 trials at 10k rows. The indexed key counters came from the count probe compiled in the feature archive the same way.

The Rain CPU and GPU tests use the [scroll method](../scroll/method.md): 9 runs of before and after for the local candidate, and 18 runs of after and before for the pinned release, summarised as in the scroll report. The CPU probe checks the scroll distance and observer activity. The GPU probe checks the sequence, completion times and scroll distance. Neither measures display scanout.

The local candidate used the pre-change Rain archive with the three Rune dependencies redirected to the patched checkout via paths, without timers. The final comparison uses git dependencies for both builds. After is the Rain revision that pins Rune `6fa6274a7`; before is `d43664b`. The pinned row binary is named pin in the exact comparison.

The paired estimate resamples whole matched runs with replacement 10,000 times, keeping both builds together in each draw. It reports the change in median p95 and the 2.5th and 97.5th percentiles of those estimates. Treat these as descriptive ranges. Shared machine load, thermal drift and correlations between successive trials can affect both builds. A range spanning zero leaves the direction uncertain.
