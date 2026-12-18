# Scrolling and distant selection

For the follow-up on the remaining selection gap, see the [runtime profile and reuse measurements](../runtime/README.md).

[Reproduction](method.md) · [All CPU modes](final/cpu.md) · [Final raw timings](final) · [Distant selection](selection/README.md)

## Disabled Design Mode

Median of nine per-process summaries on the Apple M3 Pro. Each process contributes 60 measured steps per workload after five warm-ups. Times are µs, p50 / p95. The final release is Rain 9414d46 with Rune 45cd49915. The control is Rain 7887a99 with Rune 3b5104333. Each build ran three times in each position. See the [summary](final/summary.txt) for the CPU, Metal span and input-to-GPU columns in that order.

| Work | Previous | Rain changes only | With Rune changes |
|---|---:|---:|---:|
| Wheel CPU | 705 / 2378 | 607 / 2061 | 619 / 1992 |
| Pointer CPU | 216 / 264 | 191 / 236 | 195 / 240 |
| Wheel GPU span | 472 / 1490 | 472 / 1224 | 471 / 1469 |
| Pointer GPU span | 448 / 909 | 445 / 758 | 446 / 657 |
| Wheel input to GPU completion | 1674 / 4128 | 1586 / 3945 | 1624 / 3607 |
| Pointer input to GPU completion | 1001 / 1574 | 963 / 1342 | 961 / 1302 |

Wheel CPU p95 fell 16.2% from the matched control and finished below the [earlier 2116 µs result](../latency/README.md) before eager hover controls. Pointer p95 fell 9.1% and stayed at 545 allocation calls over 60 steps. The inspector requested zero follow-ups and allocated nothing while off. Metal spans were variable. Input through GPU completion includes CPU preparation, queueing and GPU work, excluding physical display latency.

In [the first comparison](stages/cpu.md), reducing overscan alone cut median wheel time from 699 to 659 µs but p95 went from 2159 to 2204 µs. Combining it with the simpler button lowered p95 to 2096 µs. The [first Metal sweep](stages/gpu.txt) showed higher wheel tails for the new buttons. In [the next comparison](borrowed/cpu.md), borrowing the keys removed 448 allocations across the 60 wheel steps, with p95 at 2068 µs versus 1974 before borrowing. See also [Metal results](borrowed/gpu.txt). The longer comparison above includes the combined changes. It gives a stronger check of the net result than the small individual trials.

With inspection enabled, compact wheel CPU p95 fell from 1809 to 1705 µs. Expanded increased from 2530 to 2590 and pinned from 1844 to 1869. Pinned wheel allocations rose from 26,764 to 27,837. The small tail differences do not establish a consistent effect across modes.

## Distant row selection

[Controls and per-optimization measurements](selection/summary.txt) · [Indexed row counters](counts.txt)

20 serial rotations, each with five fresh lists per size and build. Times in µs include the mutable update and one frame.

| Rows | Main selection | Previous selection | Final selection | Requested bytes previous → final | Append main → final |
|---:|---:|---:|---:|---:|---:|
| 10,000 | 54 | 66.5 | 64 | 15,190 → 11,452 | 85.5 → 67 |
| 200,000 | 52.5 | 61 | 61 | 15,272 → 11,506 | 345.5 → 97 |
| 1,000,000 | 57 | 64 | 63 | 15,272 → 11,506 | 1710 → 249.5 |

Rune reuses the resolved row when safe and keeps the incoming allocation when combining a first transaction. Sources requiring tracked dependency reads still rebuild under the recorder. The merge clears handler-local values and runs the existing custom field rules. Indexed cold forward calls stayed at 60 against 200,023 eager and append traffic stayed at 14,154 bytes.

The selection gap to main remains 6–10 µs. An empty mutable update on the previous runtime took 56.46 µs at 10,000 rows, versus 60.31 for the selection control. A diagnostic with an explicit no-state-change declaration took 13.73 µs. It would be incorrect to assume no state change merely because a closure also selects text. The primary comparisons retain the original update and frame.
