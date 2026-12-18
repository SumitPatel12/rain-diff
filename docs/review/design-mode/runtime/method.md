# Reproducing the runtime comparison

Use a disposable directory. Copy `instrument.py`, `build`, `compile` and `timed.rs` there. Set `RAIN` and `RUNE` to the absolute checkout paths. Use the toolchains from the two Rain revisions. The commands assume a populated Cargo cache.

```sh
mkdir -p old/rune new/rune
git -C "$RAIN" archive a5a435c | tar -xf - -C old
git -C "$RAIN" archive dd11572 | tar -xf - -C new
git -C "$RUNE" archive abad227d9 | tar -xf - -C old/rune
git -C "$RUNE" archive 45cd49915 | tar -xf - -C new/rune
python3 instrument.py
sh compile old 1.95.0 oldphase
sh compile new 1.99.1 newphase
./oldphase > old.out 2> old.ns
./newphase > new.out 2> new.ns
```

The saved files keep only the first PHASE after each CASE. The parser also accepts the full stderr. Diagnostic times include timer overhead. The CASE write occurs between update and frame, so discard instrumented whole-step times from stdout. The virtual measurement column is a sub-scope of other commit work.

For clean timings use fresh Rain archives with their own unmodified manifests and git dependencies. Copy [rows.rs](../rows.rs), [controls.rs](../scroll/selection/controls.rs) and [counts.rs](../counts.rs) alongside the build scripts. For each archive run the following using the matching Rust version and distinct output names.

```sh
sh compile "$archive" "$version" "$name" rows
sh build "$archive" "$version" "$name-control" controls
./"$name-control" > "$name.ctrl"
```

Use [run.py](../scroll/selection/run.py) from a directory containing the three executables named main, latest (pre-change), and reuse. Run `python3 run.py reuse > idle.rows`. Each of 12 rotations uses five fresh lists per size per executable, with alternating order. Collect the median within each process, then across processes. Run `python3 -B report.py` here to summarize the raw files. The controls use 100 trials at 10k rows. For the indexed key counters compile counts in the feature archive with the same build script.

The Rain CPU and GPU tests use the [existing harness](../scroll/method.md). For the local candidate use `RUNS=9` with before and after. For the pinned release use `RUNS=18` with after and before. Run tails.py and summarize.py as in the scroll report. The CPU probe checks the scroll distance and observer activity. The GPU probe checks the sequence, completion times and scroll distance. Neither measures display scanout.

The local candidate used the pre-change Rain archive with the three Rune dependencies redirected to the patched checkout via paths, without timers. The final comparison uses git dependencies for both builds. Use the Rain revision that pins Rune `6fa6274a7` as after and `dd11572` as before. The pinned row binary is named pin in the [exact comparison](exact.rows). For each CPU and Metal directory run the following from that directory.

```sh
python3 ../../scroll/tails.py before after
python3 ../../scroll/summarize.py cpu.txt
python3 ../pairs.py .
```

The last command resamples whole matched runs with replacement 10,000 times, keeping both builds together in each draw. It reports the change in median p95 and the 2.5th and 97.5th percentiles of those estimates. Treat these as descriptive ranges. Shared machine load, thermal drift and correlations between successive trials can affect both builds. A range spanning zero leaves the direction uncertain.
