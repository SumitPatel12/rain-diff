# Rain and Rune design mode review · 18 December 2026

[Follow-up fixes, trade-offs and measurements](design-mode/after.md) address the findings below. This document records the original review.

**Hold release for inspection scroll cost and measurement accuracy. Preserve indexed row keys.** The largest measured cost occurs when scrolling under the inspector. Two independently reproducible correctness issues affect the reason to use it, checking spacing and tracking a specific element.

Reviewed Rain a5a435c6 → 8ee06ac2 and Rune b9afa8288 → 5d51dd88e. Scope covers the feature diffs, including Rain's dependency migration and the port of indexed keys. It excludes a standalone audit of upstream history. Three independent reviewers covered Rust practice, performance, and adversarial QA and security. I checked their findings against the sources and repeated the structural probes. No production changes in this review.

[All 96 files and changed ranges](design-mode/coverage.md) · [Rain libraries and lockfile](design-mode/perf-rain-libs.md) · [Rune inspector](design-mode/perf-rune-inspector.md) · [Rune rows](design-mode/perf-rune-rows.md) · [Reproduction](design-mode/README.md)

The changed ranges reconcile to 2,879 additions and 3,945 deletions in Rain, 1,034 additions and 120 deletions in Rune. Review decisions group adjacent lines by behavior. Timings apply to operations. Individual lines have no inferred timings.

## 1. Rain refreshes metadata across the scene during inspection

**High, measured.** Rain `crates/rain-app/src/design/mod.rs:83–110,209–265`. A changed identity sequence triggers a full `rt.elements()` before discarding the inspector subtree. The motion pass still visits that subtree. Comparing a selection can also repeatedly search the snapshot for the pin. Rune's full conversion builds owned paths and metadata even for unrelated nodes.

Release, Apple M3 Pro, headless m.patch, 1600 × 1000. Three independent processes per mode. Median of each run's p50 and p95 over 60 measured steps after five warmups. Each wheel sequence moved 3,900 pt. Counts are sums per 60 measured steps and matched across all three repeats.

| Wheel mode | Step p50 / p95 ms | Observer p50 / p95 ms | Allocation calls | Inside observer | Reconciles |
|---|---:|---:|---:|---:|---:|
| Rain main | 0.798 / 2.804 | — | 51,355 | — | — |
| Feature off | 0.804 / 2.305 | <0.001 / <0.001 | 27,553 | 0 | 0 |
| Paused | 0.777 / 2.195 | <0.001 / <0.001 | 25,460 | 0 | 0 |
| Compact | 6.327 / 8.125 | 4.162 / 5.056 | 977,390 | 887,012 | 60 |
| Expanded | 7.599 / 9.800 | 5.087 / 6.102 | 1,019,157 | 894,458 | 60 |
| 4 pt grid | 6.346 / 8.519 | 4.209 / 5.222 | 1,018,916 | 887,012 | 60 |
| Pinned grip | 0.927 / 6.929 | 0.176 / 4.597 | 206,837 | 180,073 | 0 |
| Pin plus Alt | 5.996 / 7.553 | 3.892 / 4.322 | 985,769 | 892,966 | 60 |

Compact wheel p50 was 7.87× off. The observer accounted for 90.8% of compact allocation calls. Pinning alone still has a long tail even with no immediate reconciles. By contrast, stationary compact observation cost 124 µs median and zero allocations. Expanded stationary observation added four allocations per step. Grid pointer motion took 105,151 total allocations versus 65,744 compact with zero observer allocations in both. Profile overlay construction separately. These probes isolate the observer as a unit. They do not attribute all its work to a particular call.

**First change to test.** Count snapshot rebuilds and hydrated nodes. Let Rune expose lightweight, presented hit geometry with stable identity and a metadata change indicator. Fetch owned details only for hover, pin, comparison, ancestors and explicit copy. Keep reverse-order picking, transparent wrapper handling, secure redaction and clip checks. Reuse scratch space. Compare this against a simpler incremental metadata cache under both steady scrolling and complete replacement. Reject any optimization that preserves a stale pin or loses a hovered target. Re-run the same harness and report allocations and tails before accepting a design.

**Off-mode guard.** Main → feature pointer p50 fell from 577 to 275 µs while p95 rose from 1,266 to 2,167 µs. All three feature p95s exceeded their baseline counterparts. Investigate with a longer, randomized-order trace and the same toolchain, then toggle only the frame hook on one Rune revision. Initial scene sizes differed (2,407 vs 2,088 elements), as did compilers (1.95.0 vs 1.99.1) and dependencies. The branch comparison cannot assign causality. No observer allocations were recorded while disabled. Desktop callback registration, compositor work, input latency and idle power remain unmeasured.

[All 24 workloads](design-mode/timings.md) · [72 run summaries and pin observations](design-mode/rain.txt). Steps include one frame and immediate reconciliation. They exclude GPU presentation and any remaining queued frames. No refresh-rate guarantee follows.

## 2. Virtual-list padding is wrong

**High for alignment, reproduced.** Rune `crates/rune-runtime/src/runtime/elements.rs:297–304` subtracts layout borders from the inset. `commit/measure/virtuals/window.rs:731` includes virtual spacers in that inset. A painted list with 2,000 fixed rows and zero authored padding reported **38,800 pt bottom padding**. After revealing row 1,000 it reported **18,820 pt top and 19,180 pt bottom**. The list had virtual_extent=false and the row itself reported zero. This affects the list container. A gap between child and parent can legitimately include empty virtual space.

Keep placement inset intact. Expose resolved component padding before adding spacers. Test asymmetric padding, snapped layout borders, both axes and directions, start, middle and end. Check the panel and copied LTRB fields against the fixture. [Reproducer](design-mode/qa-vpadding.rs)

## 3. Pin identity can stay stale

**High for comparison, reproduced three times.** Rain `design/mod.rs:90–108` caches full metadata by ID, sampled text signature and flags. Rune `runtime/motion/motion_elements.rs:52–66` hashes length and up to 64 bytes at each end. Rain `design/geometry.rs:59–75` compares the pin with cached text. Changing only byte 80 in a 161-byte keyed text left live **b**, cached **a**, pin retained and observer unchanged. Role and label also lack explicit invalidation in the signature.

Recheck the pinned node against current role, label and text when its metadata changes. Use a reliable revision or a direct targeted read. Keep geometry-only movement cheap. Test middle-only edits, label-only edits, recycled keys, unchanged content during reflow and secure descendants. [Reproducer](design-mode/pin.rs.txt)

## 4. Indexed selection still scans the list and malformed paths evade the fallback bound

**High for Rune callers.** Rune `runtime/virtual_list/selection_collect/request.rs:78–94` hydrates by inverse key then scans offscreen slots and splits the selector repeatedly. Empty path components match unvisited empty keys. In 20,000 rows a valid far key built 62 rows. A missing key built 10,060 including the visible work. Both `/r19999` and `rows//r19999` built **20,000** and returned no selection. This is a resource risk for callers accepting arbitrary selectors. We found no demonstrated path from untrusted diff text to this API in Rain.

Ignore empty sentinel keys. Resolve nonempty candidates with the index, preserving valid keys containing slashes and document order. Bound ambiguous and child-only fallback work. Add tests for empty components, exact keys, multiple matching ancestors and a miss. Assert returned text and callback counts. [Selector probe](design-mode/selector.rs)

## 5. Preserve the cold-start win and address rekey memory

**Measured scaling.** Rune `crates/rune-el/src/el/virtual_list/lazy.rs:77–123`. On 200,000 rows the indexed path used **60** cold forward calls versus **200,023** eager. After 0, 10 and 100 disjoint jumps, an indexed append used 60, 1,060 and 10,060 inverse calls respectively. The implementation revisits accumulated places and creates dense arrays on a version change. Rain changes the mapping version on row shape changes in `crates/rain-diffview/src/state.rs:2525–2528`. The following synthetic append measures Rune directly. It does not estimate Rain fold latency.

| Rows | Append µs | Append requested bytes | Far selection µs | Selection requested bytes |
|---:|---:|---:|---:|---:|
| 10,000 | 82 | 372,466 | 191 | 15,286 |
| 200,000 | 384 | 7,212,466 | 2,758 | 15,368 |
| 1,000,000 | 1,560 | 36,012,466 | 11,774 | 15,368 |

Medians of five release probes. Cumulative requested bytes include replacement buffers. Dense storage also existed in earlier implementations. No historical regression claim. Test reusable storage or paged metadata and a proven append fast path. Preserve offscreen measured heights, anchor handling, rollback, duplicate diagnostics and copy invalidation. Profile after long traversal and shrink. [Runs](design-mode/rows.txt) · [Counters](design-mode/counts.txt)

## 6. Smaller opportunities and boundary checks

- **Syntax, confirmed.** Rain `crates/rain-syntax/src/fast.rs:19–25` builds a newline probe before Rune limits input. Direct public C# and SCSS helpers requested 8,388,611 and 8,388,613 bytes for an 8 MiB single line with newline and returned zero tokens. The normal capped C# path requested 8 bytes on that input. At 32 KiB the warm capped path requested 32,857 bytes. Apply a UTF-8 safe cap before copying in public helpers, preserve continuation semantics and test exact limits. [Samples](design-mode/syntax.txt)
- **Single element, confirmed.** Rune `runtime/elements.rs:140–168,411–413` collects into a vector then pops. A 784-byte ElementInfo fetched from 5,000 flat leaves cost three allocations and 3,155 requested bytes. Share a per-node conversion and return Option directly. Defer selection-range preparation when unnecessary. Measure again after the larger observer fix.
- **Security and routing.** Inherited secure text returned None and hash zero, with the plain control visible. Eight axis, phase and enabled-state web dispatch cases moved only enabled content and invoked zero callbacks. In a forced miss with 5,000 interactive leaves the grid visited 93 candidates with scroll-through and 92 normally. This covers Rune dispatch, excluding browser and OS bridges. Test clipboard labels, help, paths and traces separately for sensitive content. No claim of comprehensive redaction.
- **Conditional correctness.** Rain traverses parent indices directly. Rune filters unpresented nodes in full snapshots. Confirm index alignment and acyclic parents when an earlier node is absent, including retained poses and flights. No failing fixture established. Tiny nonzero offsets can format as zero while retaining a mismatch color. Test at device scales 1 and 2. Make clipped panel fields discoverable in small windows.
- **API maintenance.** Check downstream exhaustive literals for new public fields. Keep a migration note and verify default constructors and feature combinations. Measure process launch, memory and linked size before trimming Rune defaults. No cost derived from lockfile size.

## Review checklist and decision gates

1. **Product and QA.** Prioritize truthful spacing and repeatable comparison. Keep minimal failing examples, compare indexed and eager behavior, and validate outputs as well as counters. Adapted from [Turso's testing practices](https://github.com/tursodatabase/turso/blob/main/AGENTS.md).
2. **Rust and UI.** Keep ownership scopes narrow, inspect clones in frame paths and use the runtime's deterministic scheduler for UI tests. See [Zed's engineering guidance](https://github.com/zed-industries/zed/blob/main/AGENTS.md).
3. **Performance.** Separate end-to-end and isolated data, repeat representative workloads and report allocation volume alongside latency. See [Rust Performance Book benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html) and [heap allocations](https://nnethercote.github.io/perf-book/heap-allocations.html). Include high-water capacity when reviewing table scans per [Rust HashMap iteration](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.values).
4. **Adversarial and security.** Test malformed inputs and resource bounds before dispatch, then verify modal isolation, secure metadata and clipboard behavior. Require tests for wrong answers even when timings improve.
5. **Compatibility.** Review feature combinations, compiler versions and public type evolution alongside behavior. See [Tokio contribution guidance](https://github.com/tokio-rs/tokio/blob/master/CONTRIBUTING.md) and [Cargo compatibility rules](https://doc.rust-lang.org/cargo/reference/semver.html).

Start with failing padding and pin tests. Next instrument refresh, reduce hydration and rerun all modes. Independently bound Rune selection, then remeasure large lists before changing storage. Finally address syntax boundaries and run native main, Peek and Intent traces with momentum, resizing, long wrapped lines and real display presentation. The review uses targeted probes and does not certify the full suites or native performance.
