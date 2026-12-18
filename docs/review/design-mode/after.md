# Rain and Rune follow-up measurements

[Original review](../2026-12-design-mode.md) · [All Rain timings](after/timings.md) · [Raw samples](after/rain.txt) · [Harness and method](README.md)

## Release results

The clearest effect is on scroll. Compact inspection now takes 2.025 ms median, with 907 observer allocation calls across the 60 measured steps. Those calls dropped by 99.9%. Whole-step calls dropped by 91.9%. All runs moved 3,900 pt and retained the same starting element counts within each mode.

| Wheel workload | Before p50 / p95 ms | After p50 / p95 ms | Calls before → after |
|---|---:|---:|---:|
| Off | 0.773 / 2.140 | 0.768 / 2.152 | 27,553 → 26,714 |
| Compact | 6.043 / 7.805 | 2.025 / 2.921 | 977,390 → 79,056 |
| Expanded | 7.247 / 9.390 | 2.209 / 3.744 | 1,019,157 → 111,204 |
| Grid | 6.220 / 8.204 | 2.054 / 2.920 | 1,018,907 → 81,241 |
| Pin | 0.961 / 6.936 | 0.921 / 2.449 | 206,837 → 27,284 |
| Compare | 5.925 / 7.671 | 2.089 / 3.582 | 985,769 → 81,945 |

**Trade-offs.** Off-mode pointer p95 was 2.197 → 2.182 ms, still above the original main run's 1.266 ms. The observer recorded zero calls to the allocator while off. Hover still mounts controls on row transitions. Compact pointer movement now makes 1,108 allocation calls inside the observer and requests 20 reconciles versus zero previously. Total calls fell from 65,744 to 58,451, p50 was 0.850 → 0.857 ms and p95 was 0.957 → 0.949 ms. Compact and expanded stationary observation both returned to zero allocations. The pinned stationary case has 211 observer allocations, previously zero. Timing differences of a few microseconds should be treated as noise.

[Peak memory](after/memory.txt) was measured with macOS `/usr/bin/time -l` on fresh processes running only audit_observer_cost with one test thread, three repeats. Median maximum RSS was 92,471,296 bytes before, 83,935,232 after the runtime changes and 83,542,016 after trimming Kit. The trimmed test executable was 16 bytes larger than the untrimmed optimized one. There is no clear binary-size or latency win from trimming alone. The reason to keep the change is a smaller compiled feature set with identical allocation counts. These measurements exclude native application launch and production binary size.

## Rain

This pass keeps the original fixture, window, simulated clock, scroll distance, pointer sequence, warm-up, sampling and release flags. All intermediate builds use local archives of the listed commits. Rain's committed manifest pins the remote Rune source. The later Rune commit dd5377e24 updates generated API links only.

| Stage | Rain sources | Rune | Purpose |
|---|---|---|---|
| control | 8ee06ac2 | 5d51dd88e | Fresh run before fixes |
| sparse | 8ee06ac2 plus f87adc8's app files | 78e506238 | Targeted details and current pin identity |
| panel | Same with 56a0cef's app files | 78e506238 | Inline line segments, limited formatting and small-screen copy |
| final | a79d154 | 263a2c8af | Includes syntax, memo storage, secure selection, unchanged frames and final row lookup |
| lean | Same with only syntax and markdown enabled in Rune Kit | 263a2c8af | Omit unused studio components |

The two Rain probe functions ran consecutively in one test binary with a single test thread. Rename the second function in [extra](extra.rs.txt) to audit_secondary_cost and append it after [feature](feature.rs.txt). Run the [pin](pin.rs.txt) test in the same process. Build each stage in a separate archive to avoid stale Cargo timestamps. For intermediate snapshots substitute local paths to the corresponding Rune archive for the three workspace Git dependencies. The sparse and panel revisions are isolated from concurrent syntax and diff changes by applying only the app files. The original main benchmark remains in [the earlier table](timings.md).

Each retained release binary ran three times in rotating order after the builds. The sparse-only binary was measured during development with other compilation in progress. Its allocation counts are useful, but avoid drawing latency conclusions from that checkpoint. Results describe one CPU-side headless step. They exclude GPU presentation, eventual callback drain, host scheduling and display latency. The observer still walks the motion list and retains two reusable motion buffers. Owned details are limited to the inspected branches. Explicit navigation or a click without a matching hover can request a full tree through Rune's deferred handler API.

## Indexed keys and selection

[Forward, inverse and row-build counters](after/keys.txt) · [Selector stage](after/selector-rows.txt) · [Recycling stage](after/recycle-rows.txt) · [Combined](after/final-rows.txt)

| Indexed rows | Append median µs before → after | Requested bytes before → after | Selection median µs before → after |
|---|---:|---:|---:|
| 10,000 | 82 → 101 | 372,466 → 14,154 | 191 → 100 |
| 200,000 | 384 → 139 | 7,212,466 → 14,154 | 2,758 → 88 |
| 1,000,000 | 1,560 → 327 | 36,012,466 → 14,154 | 11,774 → 77 |

At 10,000 rows the five-run append median increased 19 µs. This fixture favors larger lists. The before column comes from [the original release probe](rows.txt). The isolated [first recycling run](after/recycle-checkpoint.txt) and the later serial repeat both requested the same median bytes.

The selector probe now builds 60 visible rows for each malformed input, down from 20,000. A valid distant selector still builds 62 and returns the selected text. Unknown child-only selectors retain the bounded fallback for compatibility. The cold 200,000-row indexed control still makes 60 forward key calls against 200,023 eager. Inverse checks after 0, 10 and 100 jumps remain 60, 1,060 and 10,060. Arbitrary version changes can remap every visited key.

Run [rows.rs](rows.rs) after 42bb97fa1, 78e506238 and 263a2c8af with the original procedure. The first selector checkpoint was collected during compilation of other targets. Five fresh lists per scale. Read requested allocation bytes as cumulative allocator traffic. A large sparse list may reserve up to 1,024 extra slots per dense buffer for appends. A major shrink, exhausted capacity or heavily visited list can still require a fresh allocation. Reuse does not eliminate the initial proportional storage or all per-row work.

## Inspection correctness and memory

[Five structural probes](after/inspector.txt) cover 263a2c8af. In the 5,000-leaf test the single lookup dropped from 3,155 bytes in three requests to 19 in two. The full snapshot went from 12,934,708 to 4,013,572 requested bytes. For a current motion frame use motion_element_info with the matching record. element_info by ID may count earlier presented nodes to correct parent indices. The lookup probe uses a flat tree, so it does not quantify that worst case.

Virtual-list padding stays zero before and after revealing row 1,000. The app's pin test changes the middle byte of a stable path. The live and cached text now agree and the original pin is released. Secure descendants omit sensitive content and are excluded from Rain selection. Rune retains internal keys and paths for identity. Consumers must respect ElementInfo.secure before exporting them. Existing exhaustive struct literals need the new fields or a default update expression. The web dispatch probe covers the runtime boundary only.

## Syntax and input

[Input cap](after/bounded-syntax.txt) · [Buffer reuse](after/warm-syntax.txt) · [Original syntax](syntax.txt)

Run [syntax.rs](syntax.rs) with Rain 20a0a05 then 7934a87. At 8 MiB the C# and SCSS helpers respectively requested 8,388,611 and 8,388,613 bytes initially, 2 and 4 after bounding input, and zero after eliminating unnecessary copies. The capped public path on warm 32 KiB input fell from 32,857 to 40 bytes. This fixture is one long ASCII line. Continued syntax chunks still need context and reuse per-thread scratch capacity.

[Pointer baseline](after/pointer-baseline.txt) · [Memo key reuse](after/pointer-reuse.txt) · [Probe](after/pointer.rs.txt)

The isolated debug comparison uses the original app and Rune with diff-view and syntax from 7934a87 vs 61280ff. Append the probe to the app design tests. After warm-up, six pointer crossings required six view commits and twelve line builds with either implementation. The controls still mount on the hovered line. Allocation calls with the disabled observer fell from 7,541 to 6,929 on movement and 25,645 to 24,905 on wheel. Removing the observer yielded the same savings. These are debug counts, separate from release timings.

Run [tabs.py](after/tabs.py) at Rain's root to compare the actual tab expansion functions at 20a0a05 and 432d9c6. It checks equal flags and measures the subsequent tab decision on fixture lines, plain 32 KiB lines and late tabs with empty styling and wrapping off. [Median elapsed times](after/tabs.txt) were 5,106 → 4,392 µs for 112,160 fixture lines, 22,542 → 16,502 µs for 10,000 plain lines, and 2,423 → 2,375 µs for 100 late-tab lines. The minimal Span declaration provides the two offsets used by these functions. Timings include text construction, exclude fonts and rendering, and use alternating order.

[Kit before](after/kit-before.txt) · [Kit after](after/kit-after.txt). The resolved feature set removes studio and its eleven component features. Core Rune backends, input, accessibility, media and font defaults remain enabled. A feature count does not predict shipping binary size, startup or resident memory.
