# Rune inspector performance review

Reviewed b9afa8288..5d51dd88e, 26 files. Line numbers refer to the latter. Row-key, caret, copy and virtual selection migrations are covered separately. Reviewed shared generated documentation here. Read-only repository review used stand-alone Rust probes against Rain's existing target/debug/deps/librune-dccefe27054d6153.rlib. Counts are for this local build. No timing, Cargo build, native UI exercise or browser session.

## Findings and measurements

1. **Confirmed, misleading virtual-list box measurements.** crates/rune-runtime/src/runtime/elements.rs:297–304 derives padding from inset. Virtual measurement adds before/after spacers in commit/measure/virtuals/window.rs:731. A painted 2,000-row list with zero declared padding reported [0,0,0,38800], then [0,18820,0,19180] after revealing r1000 (qa-vpadding.rs). Preserve the true geometry inset separately. Recover resolved authored padding from stored virtual-list padding using the correct axis and direction, without walking rows. Test nonzero asymmetric padding before and after a virtual window change.
2. **P3 confirmed, avoidable one-node scratch allocation.** crates/rune-runtime/src/runtime/elements.rs:140–145,160–168,411–413 collects into a Vec then pops. qa-alloc.rs counted allocations with a System allocator wrapper around warm last-leaf lookups. ElementInfo is 784 bytes here. 10, 1,000 and 5,000 flat keyed leaves produced 3 allocations totaling 3,149, 3,153 and 3,155 bytes respectively per successful single lookup. Totals match four ElementInfo slots plus path and key. The same full snapshots requested 22,090, 1,619,284 and 12,934,708 cumulative allocation bytes including Vec growth. These are requested bytes, not resident memory. Rain crates/rain-app/src/design/mod.rs:259–263 looks up one node each observation with expanded details and a selection. Share conversion via a visitor or per-node helper and return Option directly for a single ID. For the full path, consider reserving an appropriate capacity if the mounted-to-presented ratio warrants it. No frame-time impact established.
3. **Conditional costs.** Multi-node selection ranges, accessibility relations, ancestor chains and active flight searches can make a single lookup expensive. The slice iterator skips directly to one node, but setup calls selection_ranges before testing if that node even has selectable text. See selection/selectable.rs:228–248. Defer this computation for unselectable or secure single targets. Heavy nested modal or portal masks and named wheel handoffs merit focused profiling if used. No new whole-tree scan per ordinary unnamed wheel event was found.
4. **Web claim concern resolved.** qa-web.rs used RuntimeCore::web_wheel_event with both axes, unphased and precise Began, enabled and disabled. All eight claims returned (true,true). Enabled content moved by −24 on the requested axis, disabled content stayed still and callbacks remained zero. input/gesture/wheel.rs:221 claims active modals before normal target checks. This validates Rune dispatch, excluding browser bridge and DOM behavior.
5. **Hit registration counts.** qa-hits.rs used 5,000 partially overlapping visible interactive leaves. Pointer/wheel counts were 5,000/5,001 normally, 1/1 behind an ordinary modal and 1/5,002 with scroll-through. Forcing rejection of every wheel candidate at (10,5) visited 92, 1 and 93 candidates respectively. Successful queries may stop earlier. Overlap and active retained poses can affect lookup costs.

Run the probes from Rain with the following command, substituting the Rust file basename.

```sh
probe=qa-web
rustc --edition=2024 "docs/review/design-mode/$probe.rs" -L dependency=target/debug/deps --extern rune=target/debug/deps/librune-dccefe27054d6153.rlib -o "/tmp/$probe" && "/tmp/$probe"
```

## File and hunk ledger

### Modal declarations and equality

- crates/rune-el/src/el/focus.rs:200 — Pass. One bool on the modal spec. No per-node container allocated by this declaration.
- crates/rune-el/src/el/focus/modal.rs:15,200–211 — Pass. Default off. Mutates existing modal in place. Setter order and whole-window restrictions documented.
- crates/rune-el/src/el/handlers/setters.rs:442 — Pass. Other constructor defaults to false. No extra handler or capture.
- crates/rune-el/src/memo/verify/diff/handlers.rs:552 — Pass. Constant equality comparison prevents a missed change in rare handlers during verification.
- crates/rune-runtime/src/runtime/commit/apply/keep_epoch/handler_eq.rs:120,126 — Pass. One scalar comparison for paired modals prevents incorrect epoch retention after toggles.

### Scope, hit testing and dispatch

- crates/rune-runtime/src/runtime/input/focus/mod.rs:120–121,658–671 — Conditional cost. Absent feature stores an empty option. Enabled whole-window modal with a single active layer filters modal candidates in place, builds one additional bool per mounted node and walks the mask again to exclude members and inert nodes. Work occurs on scope construction. A no-lower-modal case could construct final membership directly in one pass. Preserve lower dialog ownership when optimizing.
- crates/rune-runtime/src/runtime/input/focus/query.rs:74–108 — Pass with scaling caveat. Existing non-menu path still inverts in place. New shared helper resolves underlying window and scoped modals, allocating own and host masks for reachable scoped layers. Existing build_own_mask/build_host_mask at focus/mod.rs:487–540 can repeat scans, including anchor and portal searches across nodes. Complexity can exceed linear for dense portals.
- crates/rune-runtime/src/runtime/input/hit/register.rs:58–65,139,146 — Pass with measured storage cost above. Reuses takes_input and short-circuits when the ordinary hit was recorded. Suppressed interactive targets can occupy the wheel grid while pointer eligibility remains guarded. An ordinary modal may repeat membership checks for suppressed elements.
- crates/rune-runtime/src/runtime/input/pointer/mod.rs:22 — Pass. Module inclusion only.
- crates/rune-runtime/src/runtime/input/pointer/underlay.rs:1–45 — Pass with profiling caveat. Lines 7–33 use bounded mask checks, preserve axis and exit rules. Lines 35–44 return immediately without the mask. Enabled mode issues a fresh reverse wheel query with ID lookup per candidate, potentially in addition to ordinary gesture routing. Existing grid or retained-pose lookup is reused. No list allocation in the predicate.
- crates/rune-runtime/src/runtime/input/pointer/wheel.rs:90,121–124,168–169,277,291,375,591 — Pass with inherited cost. Overscroll, chain ownership, named target, run continuity and vertical-to-horizontal mapping use wheel eligibility. Layer check is constant per visited viewport. Line 375 adds retargeting in the direct entry point. Named wheel_scroll_viewport at lines 159–169 already searches nodes per ancestor, potentially O(depth × mounted nodes) before a match. New checks happen after that search. Profile named handoffs before introducing another index.
- crates/rune-runtime/src/runtime/scroll/trackpad.rs:598 — Pass. Reuses ID lookup for live pan validation with the wheel-aware predicate.
- crates/rune-runtime/src/runtime/scroll/trackpad/host.rs:456,490,581 — Pass. Active pan, vertical run and horizontal owner validation retain their keyed checks. No candidate-list construction added.
- crates/rune-runtime/src/runtime/scroll/x.rs:391,627 — Conditional cost. Retargeting precedes delta sanitation and apply_delta, so zero-delta phase boundaries can pay for a hit query while enabled. Horizontal validation reuses existing owner lookup. Preserve terminal gesture state changes if eliminating redundant queries.

### Box metrics and snapshots

- crates/rune-el/src/el/element_info.rs:37–39 — Pass. Fixed zero initialization without heap allocation.
- crates/rune-el/src/runtime/elements.rs:79–86 — Pass with memory tradeoff. Nine added f32 values per snapshot entry. The declared payload adds 36 bytes before struct padding. Actual struct size measured above. No change to the separate MotionElement type from these fields.
- crates/rune-runtime/src/runtime/api/elements.rs:13–19 — Pass. Thin forwarding wrapper, documents parent index and synthetic limitations.
- crates/rune-runtime/src/runtime/commit/device.rs:5–10 — Pass. Reuses existing four snapped widths and ordering. No second snapping pass added to layout.
- crates/rune-runtime/src/runtime/elements.rs:137–145,167,297–304,360–363,413,427 — Findings 1–3. Uses node index and bounded range. Reuses inset, converts CSS side order, clamps layout subtraction and reduces four widths. Full snapshots now do constant work per presented node even when borders are absent. Single lookups skip synthetic enumeration. Flight sources receive zero-valued fields.
- crates/rune-runtime/src/runtime/selection/highlights.rs:360 — Pass. Synthetic highlight fixed fields only. Existing snapshot construction inherits the larger record.
- crates/rune-runtime/src/runtime/selection/links.rs:759 — Pass. Same fixed fields for synthetic links. No additional traversal.

### Tests and docs

- crates/rune/src/runtime/elements_tests.rs:62–87 — Good asymmetric snapping and inset checks plus full vs indexed parity. Add painted virtual container, selection spanning multiple nodes, missing ID and allocator-count regression cases.
- crates/rune/src/runtime/input/wheel_passes_below_tests.rs:10–111 — Fixture and native button/wheel isolation at 68, lower dialog trackpad routing at 83 and disabled/scoped/inert gates at 97. Test-only fixed workloads. Consider adding web probe cases, toggling during momentum, named handoff and dense grid candidate checks.
- changelog/unreleased/2026-12-18-element-box.md:1 — Qualification needed pending virtual padding correction. No execution cost.
- changelog/unreleased/2026-12-18-modal-scroll-through.md:1 — Matches tested input model. No execution cost.
- docs/api-index.md:5–1174, especially 472 — Normalized diff leaves count changes and two API additions after removing source line shifts. No runtime changes.
