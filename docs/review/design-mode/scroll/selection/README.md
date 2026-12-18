# Distant virtual text selection

The [row probe](../../rows.rs) times one append, then selection of a previously unmounted row three rows from the old end. The selection time includes `Runtime::update` and one headless frame. The closure has mutable access to app state, so the runtime still owes it a view commit. The test verifies the selected string outside the timed interval.

## Findings

In the combined 20-run comparison, median distant selection at 10k, 200k and one million rows went from 66.5/61/64 µs to 64/61/63 µs. Main measured 54/52.5/57 µs, leaving a 6–10 µs difference. Small timing differences varied by run. The repeatable gain is a 24.6% reduction in requested bytes. The first cold transaction now retains its 2,544-byte allocation and the selected row can reuse its already collected text, saving a further 1,194–1,222 bytes. Deferred reads still trigger a recorded build. The combined build appended in 67/97/249.5 µs versus main’s 85.5/345.5/1,710 µs, requesting 14,154 bytes at all sizes.

## Controls

[Control samples](controls.txt) · [Scope samples](scopes.txt) · [Summary](summary.txt)

[controls.rs](controls.rs) runs 100 cycles of four cases at 10,000 rows in a single process. The columns are case number, update ns, total ns including the update and frame, requested bytes, and whether the result equals the distant string. The latter is expected to be false for the empty update and the mounted target. Each case gets a fresh runtime.

| Case | Change | Median µs |
|---|---|---:|
| 0 | Ordinary update selecting the distant row | 60.31 |
| 1 | Empty update, forcing an ordinary view commit | 56.46 |
| 2 | Same distant selection via update_if returning false | 13.73 |
| 3 | Ordinary update selecting mounted r10 | 64.79 |

The empty update accounts for most of the ordinary frame cost. A caller that knows the closure has no state changes can use `update_if` returning false. Automatically inferring that from a selection request would miss real state changes made in the same closure. The production change keeps the existing commit semantics.

The diagnostic build times individual sections separately. The mounted node scan took 333 ns and handling the unmounted request took 2,250 ns in case 0. That includes 416 ns pinning. These durations include timer overhead. Each scope line reports ns for list and candidate lookup, row construction, matching, pinning, endpoint resolution and selection, then the overall unmounted request. Each following scan line reports ns for the initial name lookup. Cases 0 and 2 alternate. Logging occurs after the internal timestamps and changes overall frame timing. We use the uninstrumented build for whole-step measurements.

For the two control runs use a disposable archive of Rune 3b5104333. Build [controls.rs](controls.rs) as in the [row benchmark procedure](../../README.md) with the Rain release dependencies. For the internal scopes only, run the following from the archive with `d` pointing at this directory. Rebuild Rune with `cargo build --offline --release -p rune` in the Rain workspace using the local archive for the dependency. Recompile controls.rs and capture its stderr.

```sh
p=crates/rune-runtime/src/runtime/virtual_list/selection_collect/request.rs
python3 "$d/instrument.py" "$p" > "$p.new" && mv "$p.new" "$p"
```

## Release comparisons

Use the [earlier procedure](../../latency/rows/README.md) and keep the same main and latest executables. For each experimental variant, use a separate archive of 3b5104333 and apply the indicated production files from the final Rune revision. Build the Rain app library against it with the release profile, then compile rows.rs against that build. Both intermediate builds isolate a single change.

| Name | Rune source |
|---|---|
| main | Rain main's pinned abad227d9 |
| latest | 3b5104333 before these changes |
| pin | d360403d3, the two runtime virtual_list/selection_collect files |
| tx | Only the 45cd49915 diff for el/tx/cold.rs and input/action/queue.rs |
| combined | 45cd49915 with both changes |

Place executables with the names above in one directory. Run the commands there. Each test includes each executable once per rotation, reversing alternate sets of rotations. Runs are serial. No warm-up samples are discarded. Main uses its own toolchain and older runtime. Release numbers capture CPU work only. Run count and metrics are in [summary.txt](summary.txt). Each row lists the median of the within-process medians from five fresh lists per size. The raw columns are rotation, build name, list length, append µs, append requested bytes, selection µs, selection requested bytes.

```sh
python3 "$d/run.py" pin > "$d/pin.txt"
python3 "$d/run.py" tx > "$d/tx.txt"
python3 "$d/run.py" pin tx combined > "$d/combined.txt"
python3 "$d/summarize.py" > "$d/summary.txt"
```
