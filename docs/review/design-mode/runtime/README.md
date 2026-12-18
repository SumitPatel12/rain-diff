# Runtime update and distant selection

Rain main at `a5a435c` uses Rune `abad227d9`. The pre-change feature branch at `dd11572` uses Rune `45cd49915`. The former is the user-visible comparison across two generations of Rune and their Rust toolchains. The latter isolates the effect of this patch.

## Where time went

Median microseconds across 100 fresh 10k-row runtimes, selecting the distant row after append. Nested timers were inserted in disposable archives. Each residual was computed per sample before taking the median. Components may therefore differ slightly from the total.

| Scope | Main | Before patch | Difference |
|---|---:|---:|---:|
| Update before frame | 0.21 | 0.67 | +0.46 |
| Frame outside commit | 17.73 | 13.38 | −4.35 |
| Commit outside measure_view and apply | 1.88 | 2.67 | +0.79 |
| View outside build_tree and solve | 7.96 | 19.67 | +11.71 |
| Build tree including virtual window | 12.25 | 9.13 | −3.12 |
| Solve layout | 2.00 | 1.08 | −0.92 |
| Apply | 10.63 | 14.08 | +3.45 |
| Full frame | 52.40 | 59.96 | +7.56 |

The largest increase includes flattening, which turns elements into runtime nodes. A separate macOS stack sample of repeated selections pointed to `flatten::enter_node`, memory copies and growth reconciliation. The view residual includes other setup and cleanup, so it cannot be charged entirely to flattening. An empty mutable update paid almost the same commit cost. The distant key lookup alone does not explain the gap.

Rune rejected plain text reuse whenever either side was selectable. Comparing the two selectability flags lets unchanged leaves pass the existing style, content, cursor, inheritance and layout checks. Active frozen maps still block this path. No new cache or application hint is required. Each trial still uses an ordinary mutable update and verifies the selected string after the frame.

## Isolated release trials

Median µs across [12 rotations](idle.rows) with five fresh runtimes per size in each process. The first exploratory pass overlapped compilation and was discarded. All sizes use the same append followed by distant selection.

| Row count | Main select | Before | Reuse | Main append | Before | Reuse |
|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 53 | 65 | 53.5 | 88.5 | 67 | 57 |
| 200,000 | 52.5 | 60 | 50.5 | 350.5 | 96.5 | 88 |
| 1,000,000 | 55 | 63 | 51 | 1,698.5 | 250 | 239 |

Requested allocation bytes per selection dropped by 1,599 at every size. At one million rows they fell from 11,506 to 9,907, versus 133,834 on main. Append still requested 14,154 bytes at all sizes. The [indexed counters](counts.txt) match [the previous counters](../scroll/counts.txt) byte for byte.

The [100-trial controls](controls.ctrl) help separate commit time from the cost of processing selection. These medians include update and frame. Cases run in a fixed order within each process and can differ from the rotated benchmark.

| 10k control, µs | [Main](main.ctrl) | [Before](current.ctrl) | Reuse |
|---|---:|---:|---:|
| Distant | 51.88 | 59.46 | 49.44 |
| Empty mutable update | 48.83 | 56.04 | 45.92 |
| Distant with explicit unchanged state | 17.38 | 13.27 | 13.79 |
| Mounted | 50.98 | 64.21 | 54.92 |

Mounted selection still took about 4 µs longer than main. The unchanged-state control bypasses the optimized work. Differences below a microsecond are difficult to resolve in these runs.

## Pinned build

The release built with Rune [6fa6274a7](https://github.com/SumitPatel12/rune/commit/6fa6274a7d34e6381cbcfd89df485c6bb685bf68) repeated the comparison with all three builds using git dependencies. The [raw rows](exact.rows) and [summary](summary.txt) include both timing and allocation results.

| Row count | Main select | Before | Pinned | Main append | Before | Pinned |
|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 53 | 63.5 | 54.5 | 84.5 | 66.5 | 57.5 |
| 200,000 | 53 | 60 | 50 | 362 | 97.5 | 89 |
| 1,000,000 | 56 | 62.5 | 52.5 | 1,685 | 250 | 240 |

The final pin saved 9–10 µs per distant selection versus the prior feature branch. It trailed main by 1.5 µs at 10k and led by 3–3.5 µs at the two larger sizes. Each trial reports integer microseconds, so the small residuals are near the measurement resolution.

## Scrolling and pointer checks

The [first nine pairs](paired/summary.txt) used a local path build. Wheel CPU p95 increased by 45 µs and pointer input to GPU completion increased by 317 µs. The [18-pair pinned run](pinned/summary.txt) reversed the starting order, gave each binary nine starts in each position and used git dependencies on both sides. The large pointer difference reversed direction. GPU tails varied enough that the two runs do not establish a repeatable GPU speedup.

With Design Mode off, median p95 in µs across the 18 pairs was as follows. The final column gives the [paired bootstrap range](pinned/change.txt) for the difference, rounded to the nearest µs.

| Work | Before | Pinned | Change range |
|---|---:|---:|---:|
| Wheel CPU | 2,075.5 | 2,077.5 | −138 to +144 |
| Pointer CPU | 236 | 234.5 | −6 to +7 |
| Wheel Metal span | 650.4 | 646.7 | −627 to +92 |
| Pointer Metal span | 620.3 | 590.0 | −137 to +4 |
| Wheel input to GPU completion | 3,622.2 | 3,592.3 | −551 to +202 |
| Pointer input to GPU completion | 1,258.1 | 1,173.9 | −361 to −15 |

All wheel runs moved 3,900 points. Pointer and wheel allocation counts stayed at 545 and 38,824 respectively per 60 steps. The disabled observer allocated nothing and scheduled no follow-ups. The [full CPU results](pinned/cpu.md) include mixed changes with the inspector enabled. Paused wheel p95 rose from 1,866 to 1,962.5 µs after falling slightly in the [first trial](paired/cpu.md). Compact rose from 1,648.5 to 1,697 µs and expanded fell from 2,473 to 2,458 µs.

[Reproduction and limitations](method.md) · [Phase and control summaries](summary.txt)
