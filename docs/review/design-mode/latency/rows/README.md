# Indexed virtual rows

[Raw observations](raw.txt) · [Summary](summary.txt) · [Latest key counts](counts.txt)

The earlier five-sample 10,000-row append regression did not reproduce. The latest build beat main in all 24 paired runs and the original design build in 22, tying once. No row algorithm change was needed. At every size, the latest build still spends 7.5–12.5 µs longer than main on distant selection, requesting about 89% fewer bytes. Main uses an older runtime, different feature flags and an older compiler. These comparisons alone cannot attribute the selection gap to an individual change.

| Probe | Rune commit | Rust | Build |
|---|---|---|---|
| main | abad227d9 | 1.95.0 | Rain main |
| old | 5d51dd88e | 1.99.1 | Original design review |
| current | 263a2c8af | 1.99.1 | Previous optimized design build |
| latest | 3b5104333 | 1.99.1 | Latest design build |

Use the [release probe procedure](../../README.md) for [rows.rs](../../rows.rs) and name the four binaries as above. The two intermediate binaries are the retained review executables. The main and latest probes use release dependencies from the respective Rain app test builds. Compile [counts.rs](../../counts.rs) with the same release flags against the latest Rune to reproduce the key counts. Each tuple counts forward lookups, inverse lookups and row builds in order.

Run `python3 run.py > raw.txt` in the directory containing the four binaries. Each of the 24 possible orders runs once, serially. Each process exercises five fresh lists at each of three scales, including the first sample. Columns are permutation number, build, starting row count, append µs, requested append bytes, distant selection µs and requested selection bytes. Every selection verifies the returned text. Times include runtime update and one headless frame, excluding GPU and display.

Run `python3 summarize.py raw.txt > summary.txt`. The summary reports the median across 24 process medians for each metric. Paired deltas compare the latest append median with each other build's append median in the same permutation, then take the median of those 24 differences. A negative value favors the latest build.
