## Rain

53 files changed, 2879 insertions(+), 3945 deletions(-)

Each range is start,count in base → feature order. A zero count marks an empty side. Companion ledgers give the detailed decisions.

| File | Changed ranges | Review |
|---|---|---|
| Cargo.lock | See per-package ranges in ledger | [Rain libraries](perf-rain-libs.md) |
| Cargo.toml | 26,1 → 26,1 · 29,4 → 29,4 | [Rain libraries](perf-rain-libs.md) |
| README.md | 32,1 → 32,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-app/src/app/mod.rs | 124,0 → 125,1 · 314,0 → 316,1 | Empty vectors at startup. Check state clone sites before retaining more snapshot data. |
| crates/rain-app/src/design/geometry.rs | 0,0 → 1,215 | 1–18 Fixed arithmetic. 19–49 Reverse pick with ancestor walks and selector construction for anonymous segments. 50–76 Owned metadata on pin, linear lookup. 77–102 Sibling scan and history only on keyboard. Tests through 215 exercise clipping, virtual extent and recycling with fresh snapshots. Add a live stale cache test. |
| crates/rain-app/src/design/input.rs | 0,0 → 1,94 | 1–20 Drop state on toggle, clear history on escape. 21–70 Key routing, repeat gates and one explicit report per copy. Remaining shield handlers update the pointer even when unchanged. Test identical events before introducing a guard. |
| crates/rain-app/src/design/mod.rs | 0,0 → 1,323 | 1–80 State and cached hit. Cloning a populated Design duplicates the vectors. 81–112 Full refresh and metadata invalidation dominate scroll allocation. 113–142 Formatting is copy-triggered. 143–172 Repeated linear pin resolution, keep one validated index per snapshot. 173–208 Disabled attach returns early. Check platform hook impact separately. 209–266 Compare before and after, clone detailed fields, re-query primary. 268–323 Stable path details test needs compact identity changes. |
| crates/rain-app/src/design/overlay.rs | 0,0 → 1,345 | Formatting allocates strings. Rounding can show zero for a tiny nonzero offset. Grid work grows with viewport edges divided by spacing. Dimension label trials are bounded but inspect prior rectangles. Reuse formatting only after isolating costs. Tests from 268 cover overlap and style, add tiny nonzero deltas and smaller screens. |
| crates/rain-app/src/design/overlay/panel.rs | 0,0 → 1,220 | Limit breadcrumb traversal and reuse measured fields for clipboard. Placement evaluates a bounded candidate set. Panel computes fields before clipping rows. Defer hidden formatting in the visible panel only, preserve full copy. |
| crates/rain-app/src/icon.rs | 1,2 → 1,1 | Documentation change. No runtime work. |
| crates/rain-app/src/keys.rs | 296,0 → 297,4 | Check shortcut before normal routing. Verify repeat, focus and recording precedence. |
| crates/rain-app/src/lib.rs | 7,0 → 8,1 · 656,2 → 657,1 | Frame observer installed for lifetime of window. Disabled observer did zero measured allocations. Desktop scheduling requires separate tracing. |
| crates/rain-app/src/note_window.rs | 1,2 → 1,1 · 9,0 → 9,1 · 28,1 → 28,1 · 29,0 → 30,1 · 34,0 → 36,16 · 42,2 → 59,1 · 74,4 → 90,2 · 89,1 → 103,4 · 115,0 → 133,4 · 226,0 → 248,35 | Window-local state, equality excludes inspection. Check cloning of large snapshots. Repeat wheel and resize traces on this window independently. |
| crates/rain-app/src/palette.rs | 19,0 → 20,1 · 137,0 → 139,6 · 447,0 → 455,1 | Extra entry on catalogue construction. Check shortcut discovery, no new per-row loop. |
| crates/rain-app/src/peek_window.rs | 1,2 → 1,1 · 8,0 → 8,1 · 12,1 → 12,1 · 13,0 → 14,1 · 18,0 → 20,16 · 29,2 → 46,1 · 49,4 → 65,1 · 57,1 → 70,4 · 67,0 → 84,4 · 110,1 → 130,1 · 126,2 → 146,1 · 137,0 → 157,34 | Window-local state, equality excludes inspection. Check cloning of large snapshots. Repeat wheel and resize traces on this window independently. |
| crates/rain-app/src/tests/composer.rs | 304,1 → 304,9 · 773,1 → 781,1 | Keyboard fixture migration. Keep editor focus regression checks. |
| crates/rain-app/src/tests/counts.rs | 319,2 → 319,2 | Expected matching row builds move from 12 to 11. Check matched identities alongside count to detect a missing mark. |
| crates/rain-app/src/tests/design.rs | 0,0 → 1,190 | Headless observer settles with bounded retries. Full snapshots and report extraction in assertions excluded from timed loops. Gallery needs GPU, assert padding values during scrolling too. |
| crates/rain-app/src/tests/design_input.rs | 0,0 → 1,93 | Shield, palette, modifier and grid assertions. Add momentum cancellation and repeated activation while editing. |
| crates/rain-app/src/tests/mod.rs | 9,0 → 10,2 | Static registration only. |
| crates/rain-app/src/view/board.rs | 269,1 → 269,1 · 394,1 → 394,1 · 482,1 → 482,1 · 559,1 → 559,1 · 609,1 → 609,1 · 703,1 → 703,1 · 764,1 → 764,1 · 980,1 → 980,1 · 1005,1 → 1005,1 · 1026,1 → 1026,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/conversation.rs | 66,1 → 66,1 · 398,1 → 398,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/diagram.rs | 351,1 → 351,1 · 406,1 → 406,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/diff.rs | 112,1 → 112,1 · 238,1 → 238,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/finish.rs | 264,1 → 264,1 · 293,1 → 293,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/messages.rs | 178,1 → 178,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/mod.rs | 123,1 → 123,1 | Attaches inspector after content. Preserve the early return before constructing any overlay. |
| crates/rain-app/src/view/overview.rs | 415,1 → 415,1 · 840,1 → 840,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/palette.rs | 89,1 → 89,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/peek.rs | 223,1 → 223,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/picker.rs | 87,1 → 87,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/selection.rs | 1,2 → 1,1 · 18,2 → 16,0 · 46,3 → 43,1 · 64,5 → 59,9 · 70,1 → 69,1 · 147,1 → 146,1 · 212,1 → 211,1 | Active selection measures both endpoints and performs scoped layout lookup for wrapped height. Benchmark long wrapped drag before caching. Invalidate on scale and wrap changes. |
| crates/rain-app/src/view/status.rs | 286,1 → 286,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/tabs.rs | 114,1 → 114,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/tour.rs | 316,1 → 316,1 · 364,1 → 364,1 | Press callback API migration. Same capture and event intent. No added iteration or explicit allocation in this hunk. |
| crates/rain-app/src/view/ui.rs | 29,1 → 29,1 · 92,1 → 92,1 | Typed press and text conversions. No new explicit app loop. Check owned vs borrowed strings in profiles. |
| crates/rain-comments/src/ui.rs | 565,1 → 565,1 · 665,1 → 665,1 · 722,1 → 722,1 · 780,1 → 780,1 · 831,1 → 831,1 · 833,1 → 833,1 · 839,1 → 839,1 · 844,1 → 844,1 · 850,1 → 850,1 · 854,1 → 854,1 · 907,1 → 907,1 · 911,1 → 911,1 · 932,1 → 932,1 · 934,1 → 934,1 · 968,1 → 968,1 · 1023,8 → 1023,9 · 1089,1 → 1090,1 · 1153,2 → 1154,2 · 1494,1 → 1495,1 · 1524,1 → 1525,1 · 1558,1 → 1559,1 · 1565,1 → 1566,1 · 1591,1 → 1592,1 · 1643,1 → 1644,1 · 1677,1 → 1678,1 · 1719,1 → 1720,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-diagram/src/draw.rs | 369,1 → 369,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-diffview/src/state.rs | 469,1 → 469,2 · 582,1 → 583,1 · 1393,3 → 1394,3 · 1397,0 → 1399,4 · 1419,1 → 1424,1 · 1423,1 → 1428,1 · 1425,1 → 1430,1 · 1428,3 → 1433,3 · 1435,1 → 1440,1 · 1951,2 → 1956,2 · 1956,1 → 1961,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-diffview/src/state/vim.rs | 285,1 → 285,1 · 291,1 → 291,1 · 883,1 → 883,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-diffview/src/view.rs | 1,4 → 1,1 · 96,1 → 92,0 · 388,1 → 384,1 · 420,0 → 417,2 · 500,1 → 497,0 · 644,1 → 641,1 · 698,0 → 696,1 · 1267,1 → 1265,1 · 1479,1 → 1477,1 · 1597,1 → 1595,1 · 1614,1 → 1612,2 · 1622,1 → 1621,1 · 1624,0 → 1624,2 · 1625,0 → 1627,3 · 1647,1 → 1651,1 · 1761,1 → 1765,1 · 1834,1 → 1838,1 · 1965,1 → 1969,1 · 2095,1 → 2099,8 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-diffview/tests/long_lines.rs | 286,1 → 286,6 · 289,1 → 294,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-syntax/src/fast.rs | 1,6 → 1,1 · 8,1 → 3,1 · 10,55 → 5,17 · 66,27 → 23,7 · 94,24 → 31,7 · 119,1 → 39,6 · 121,13 → 46,1 · 135,5 → 48,1 · 142,20 → 51,7 · 163,12 → 59,5 · 175,0 → 65,12 · 182,17 → 83,5 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-syntax/src/lib.rs | 2,1 → 2,1 · 26,1 → 26,1 · 115,0 → 116,5 · 208,1 → 213,7 · 286,2 → 297,1 · 297,1 → 307,1 · 299,1 → 309,1 · 312,2 → 322,6 · 329,1 → 343,4 · 434,1 → 451,3 · 443,1 → 462,1 · 450,4 → 469,2 · 455,2 → 472,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-syntax/tests/syntax.rs | 7,1 → 7,1 · 204,1 → 204,1 · 206,5 → 206,2 · 215,1 → 212,16 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-tree/Cargo.toml | 11,3 → 10,0 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-tree/src/view.rs | 457,1 → 457,1 · 482,1 → 482,1 · 606,1 → 606,1 · 717,5 → 717,3 · 801,1 → 799,1 | [Rain libraries](perf-rain-libs.md) |
| crates/rain-tree/tests/view.rs | 6,0 → 7,1 · 9,1 → 9,0 | [Rain libraries](perf-rain-libs.md) |
| docs/comment-baseline.txt | 4,1 → 4,1 · 15,1 → 15,1 | Lowered static comment ceilings only. |
| docs/decisions.md | 296,1 → 296,1 | Updated regression name for source byte limit. Keep probe bytes separate. |
| docs/design-mode.md | 0,0 → 1,71 | Instructions include LTRB and pin identity guarantees. Qualify virtual spacing and recycling until fixed. No production execution. |
| docs/keys.md | 11,0 → 12,2 · 15,0 → 18,1 | Shortcut listing matches input dispatch. No execution. |
| rust-toolchain.toml | 2,1 → 2,1 | [Rain libraries](perf-rain-libs.md) |

## Rune

43 files changed, 1034 insertions(+), 120 deletions(-)

Each range is start,count in base → feature order. A zero count marks an empty side. Companion ledgers give the detailed decisions.

| File | Changed ranges | Review |
|---|---|---|
| changelog/unreleased/2026-12-18-element-box.md | 0,0 → 1,1 | [Rune inspector](perf-rune-inspector.md) |
| changelog/unreleased/2026-12-18-modal-scroll-through.md | 0,0 → 1,1 | [Rune inspector](perf-rune-inspector.md) |
| changelog/unreleased/2026-12-18-virtual-row-index.md | 0,0 → 1,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/element_info.rs | 36,0 → 37,3 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-el/src/el/focus.rs | 199,0 → 200,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-el/src/el/focus/modal.rs | 14,0 → 15,1 · 198,0 → 200,12 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-el/src/el/handlers/setters.rs | 441,0 → 442,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-el/src/el/virtual_list.rs | 19,0 → 20,1 · 89,0 → 91,1 · 573,1 → 575,2 · 585,0 → 589,6 · 592,1 → 601,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/virtual_list/lazy.rs | 0,0 → 1,142 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/virtual_list/places.rs | 94,0 → 95,5 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/virtual_list/rekey.rs | 164,1 → 164,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/virtual_rows.rs | 241,0 → 242,1 · 249,0 → 251,2 · 258,0 → 262,6 · 399,0 → 409,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/el/virtual_rows/builders.rs | 227,0 → 228,12 | [Rune rows](perf-rune-rows.md) |
| crates/rune-el/src/memo/verify/diff/handlers.rs | 551,0 → 552,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-el/src/runtime/elements.rs | 79,1 → 79,8 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/api/elements.rs | 12,0 → 13,7 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/commit/apply/keep_epoch/handler_eq.rs | 119,0 → 120,1 · 125,0 → 127,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/commit/device.rs | 4,0 → 5,5 · 6,1 → 11,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/commit/measure/virtuals/window.rs | 204,0 → 205,6 · 221,1 → 227,1 · 266,1 → 272,1 · 310,0 → 317,2 · 337,1 → 345,1 · 367,1 → 375,1 · 383,1 → 391,1 · 434,0 → 443,3 · 436,0 → 448,13 · 522,0 → 547,1 · 693,0 → 719,3 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/commit/remount.rs | 177,0 → 178,4 · 203,0 → 208,3 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/elements.rs | 136,0 → 137,9 · 157,0 → 167,1 · 286,0 → 297,8 · 342,1 → 360,4 · 391,0 → 413,1 · 405,1 → 427,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/focus/mod.rs | 119,0 → 120,2 · 655,0 → 658,12 · 656,0 → 671,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/focus/query.rs | 74,1 → 74,15 · 76,1 → 90,1 · 85,2 → 99,2 · 89,1 → 103,1 · 93,2 → 107,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/hit/register.rs | 58,1 → 58,1 · 64,2 → 64,2 · 138,0 → 139,1 · 145,1 → 146,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/pointer/mod.rs | 21,0 → 22,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/pointer/underlay.rs | 0,0 → 1,45 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/input/pointer/wheel.rs | 90,1 → 90,1 · 120,0 → 121,1 · 123,1 → 124,1 · 167,1 → 168,2 · 275,1 → 277,1 · 289,1 → 291,1 · 373,1 → 375,1 · 589,1 → 591,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/scroll/trackpad.rs | 598,1 → 598,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/scroll/trackpad/host.rs | 456,1 → 456,1 · 490,1 → 490,1 · 581,1 → 581,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/scroll/x.rs | 390,0 → 391,1 · 627,1 → 628,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/selection/caret_browse/row_stops/scan.rs | 275,0 → 276,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/selection/caret_browse/virtual_nav.rs | 409,0 → 410,20 · 413,0 → 434,1 · 443,1 → 464,4 · 678,0 → 703,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/selection/highlights.rs | 360,1 → 360,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/selection/links.rs | 759,1 → 759,1 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune-runtime/src/runtime/virtual_list/incremental_copy/validate.rs | 7,0 → 8,17 · 30,1 → 47,1 · 84,1 → 101,1 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/virtual_list/selection_collect.rs | 154,0 → 155,5 · 183,0 → 189,4 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/virtual_list/selection_collect/request.rs | 78,1 → 78,2 | [Rune rows](perf-rune-rows.md) |
| crates/rune-runtime/src/runtime/virtual_list/window.rs | 327,0 → 328,5 · 346,0 → 352,3 | [Rune rows](perf-rune-rows.md) |
| crates/rune/Cargo.toml | 823,0 → 824,4 | [Rune rows](perf-rune-rows.md) |
| crates/rune/src/runtime/elements_tests.rs | 61,0 → 62,26 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune/src/runtime/input/wheel_passes_below_tests.rs | 9,0 → 10,102 | [Rune inspector](perf-rune-inspector.md) |
| crates/rune/tests/virtual_row_index.rs | 0,0 → 1,363 | [Rune rows](perf-rune-rows.md) |
| docs/api-index.md | 7,1 → 7,1 · 11,1 → 11,1 · 14,1 → 14,1 · 73,1 → 73,1 · 97,1 → 97,1 · 104,1 → 104,1 · 106,1 → 106,1 · 108,1 → 108,1 · 115,1 → 115,1 · 117,1 → 117,1 · 119,1 → 119,1 · 184,1 → 184,1 · 191,1 → 191,1 · 244,4 → 244,4 · 250,3 → 250,3 · 257,1 → 257,1 · 262,1 → 262,1 · 324,1 → 324,1 · 375,1 → 375,1 · 377,1 → 377,1 · 381,1 → 381,1 · 386,1 → 386,1 · 468,2 → 468,2 · 471,5 → 471,6 · 492,1 → 493,1 · 508,3 → 509,3 · 516,1 → 517,1 · 555,1 → 556,1 · 559,1 → 560,1 · 567,2 → 568,2 · 574,2 → 575,2 · 577,1 → 578,1 · 607,2 → 608,2 · 610,1 → 611,1 · 643,1 → 644,1 · 696,1 → 697,1 · 701,1 → 702,1 · 704,3 → 705,3 · 715,1 → 716,1 · 720,2 → 721,2 · 775,1 → 776,1 · 781,1 → 782,1 · 786,2 → 787,2 · 810,1 → 811,1 · 1034,1 → 1035,1 · 1077,2 → 1078,2 · 1134,1 → 1135,1 · 1143,1 → 1144,1 · 1147,1 → 1148,1 · 1149,2 → 1150,3 · 1152,1 → 1154,1 · 1154,1 → 1156,1 · 1158,1 → 1160,1 · 1160,1 → 1162,1 · 1162,2 → 1164,2 · 1165,1 → 1167,1 · 1172,1 → 1174,1 | [Rune inspector](perf-rune-inspector.md) |
