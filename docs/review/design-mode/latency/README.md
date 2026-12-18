# Rain and Rune latency follow-up

[All CPU stages](cpu.md) · [Raw CPU](cpu.txt) · [Metal method](gpu/README.md) · [Metal summary](gpu/summary.txt) · [Row probes](rows/README.md)

The previous feature build had a slower pointer tail than main. Revealing comment and ask controls by changing their opacity removed the need to rebuild the view at each row crossing. The default accessibility path continues to mount the hovered and cursor controls on demand. With inspection active the shield takes pointer input, so Rain skips preloading invisible buttons until the shield goes away.

## CPU results

Microseconds per step, p50 / p95. For each stage the observer made zero allocations and requested zero reconciliations while off. The callback still checks the enabled flag. These are whole-build comparisons, including the Rune upgrade and compiler changes. They cannot prove zero cost on every machine or for accessibility-enabled sessions.

| Stage | Rain | Rune | Disabled movement | Disabled wheel | Compact wheel |
|---|---|---|---:|---:|---:|
| baseline, main | a5a435c | abad227d9 | 581 / 1278 | 812 / 3023 | — |
| current, previous feature | 270d530 | 263a2c8af | 277 / 2179 | 795 / 2116 | 2064 / 3008 |
| smaller, less overscan | afb9479 | 263a2c8af | 196 / 1639 | 538 / 1772 | 1315 / 1827 |
| optimized, recycle inspector strings | 4ea3af6 | 3b5104333 | 193 / 1522 | 529 / 1560 | 1324 / 1858 |
| eager, paint gutter controls | fb6ed45 | 3b5104333 | 212 / 259 | 724 / 2379 | 1778 / 2364 |
| shield, final | 80fe355 | 3b5104333 | 213 / 261 | 701 / 2321 | 1307 / 1697 |

The smaller window keeps the original quarter viewport between remounts. The long-diff test scrolls to the offscreen annotation before checking its layout. Expanding 40 files held the real cursor at y = 124 pt. Estimates moved from 336 to 264 pt because unmounted headers can still have estimated heights.

Disabled movement fell from 6,776 to 545 allocations per 60 steps. Keeping actions mounted costs more during off-mode scrolling. Wheel allocations went from 26,714 to 39,010, below main's 51,355. Wheel p95 increased 205 µs versus the previous feature build. Compact movement observer calls to the allocator fell from 1,108 to 24, pinned stationary from 211 to 18 and compact wheel from 907 to 10. The observer continues to refresh live values and redact secure targets. Compact wheel total allocations rose from 79,056 to 80,371.

## GPU results

Metal hardware timestamps, µs p50 / p95. The GPU span is first command buffer start through last completion, including gaps. The end-to-end figure here begins with simulated input and ends at GPU completion. It excludes display and compositor latency. The forced stationary workload submits every frame even when the app would normally sleep.

| Work | GPU span main | GPU span previous | GPU span final | Input to GPU main | Input to GPU previous | Input to GPU final |
|---|---:|---:|---:|---:|---:|---:|
| Off stationary | 946 / 1320 | 435 / 1606 | 453 / 1527 | 1568 / 2040 | 690 / 1919 | 695 / 1766 |
| Off pointer | 959 / 1208 | 446 / 609 | 455 / 627 | 1677 / 2718 | 1065 / 3401 | 993 / 1222 |
| Off wheel | 1103 / 1467 | 471 / 637 | 479 / 657 | 2161 / 4621 | 1634 / 3359 | 1637 / 3762 |
| Compact wheel | — | 562 / 1601 | 495 / 663 | — | 3259 / 5027 | 2552 / 2987 |

The stationary GPU span p95 was higher than main in the three-process sweep. In [nine further balanced trials](gpu/stationary.txt) median p95 was 1,307 µs on main, 782 µs on the previous build and 1,011 µs on the final build. The ranges overlapped. This comparison is inconclusive.

[Peak resident memory](memory.txt) uses three fresh processes per stage and the same audit_observer_cost filter with one test thread under /usr/bin/time -l. The median was 83,968,000 bytes for the previous feature build and 78,004,224 for the final build. Main exercises only disabled mode in this filter, so its memory figure is not comparable to the three-mode feature runs.

## Reproduction

Apple M3 Pro, 1600 × 1000 at 1×. Each stage uses the [same fixture and ranks](../README.md) as the original review. The final CPU sweep runs all six builds serially in rotating order after compilation. Five warm-up steps, 60 measured, three processes per build. Every wheel trial covers 3,900 points. Use each revision's pinned toolchain with dependencies cached. The isolated release archives omit subsequent test-only corrections at the intermediate stages. The current and smaller builds share a Cargo target directory, as do optimized, eager and shield. Fresh directories in the script allow independent rebuilds.

```sh
set -eu
d="$PWD/docs/review/design-mode/latency"
work=$(mktemp -d)
sh "$d/build.sh" "$work"
cd "$work"
sh "$d/measure.sh" > cpu.txt
python3 "$d/cpu.py" > cpu.md
```

See [Metal](gpu/README.md) for the separate meter and main GPU executable. The CPU baseline has no GPU probe. Feature binaries contain both probes. The [row benchmarks](rows/README.md) compare each Rune version separately. Indexed forward lookups remain 60 against 200,023 eager. Distant selection still trails Rain main by 7.5–12.5 µs, while requesting about 89% fewer bytes.
