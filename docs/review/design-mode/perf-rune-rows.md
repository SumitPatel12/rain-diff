# Rune virtual row, selection and copy review

Compared `dev` with `5d51dd88e`. Locations below are inclusive HEAD lines. Each changed hunk has a disposition. The paths are relative to Rune. Counts come from standalone Rust 1.99.1 harnesses linked to the existing debug Rune rlib. They measure work, not release timing. No shipping code changed.

## Findings in order of impact

1. **High for large Rain diffs, dense rekey and accumulated inverse work.** Rain `crates/rain-diffview/src/state.rs:2525–28` changes the version when folding changes row shape. Rune builds 36 bytes per logical row across three fresh arrays before optional flags, maps and extents. A one-row versioned append made 7,212,466 cumulative allocation bytes for 200k rows in the release probe. The 24-byte key's empty value still takes a whole slot. Estimate and measure a paged or reusable metadata representation with per-version sparse remapping before replacing the current code. Preserve the existing cold-start win.
2. **High for Rune clients accepting selectors, reachability in Rain unproven.** A selector with an empty component matches unvisited key sentinels. Each one can cause row construction, bypassing the normal fallback limit. Even a valid exact key pays a full scan after inverse lookup. Collect exact candidates from the key index for nonempty segments and the full key, sort/deduplicate row positions to preserve current order, cap ambiguous searches, and keep bounded child-only fallback.
3. **Medium, broad or repeated selection.** Unvisited offscreen rows each request a fresh one-key vector. Reuse scratch or expose a single-key accessor. Verify key order, text and allocation counts on both large successful copies and misses. A second hydration at pin time is avoidable.
4. **Medium, adversarial invalid row source.** Duplicate repair starts at suffix 1 for every repeated key. K identical keys entail K(K−1)/2 generated suffixes if no other collisions. Duplicate input violates the documented unique-key contract. Cache a suffix cursor per duplicate family on first collision or surface a bounded diagnostic. Valid Rain keys do not trigger this path.

## Reproduction and counters

A settled 300 × 400 viewport with 20 pt rows, default fill, 200,000 total rows. Forward, inverse and builder counts are independently incremented in closures. Each instant jump targets the next multiple of 1,500 via `scroll_key_to`, then the count and version increase by one. The two small harnesses were run from a temporary directory. See [counts](counts.rs) and [selector](selector.rs).

| Setup | Cold forward | Jump forward | Append forward | Append inverse | Append builds |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eager, 0 jumps | 200,023 | 0 | 200,001 | 0 | 60 |
| Indexed, 0 jumps | 60 | 0 | 0 | 60 | 60 |
| Indexed, 10 jumps | 60 | 1,000 | 0 | 1,060 | 100 |
| Indexed, 100 jumps | 60 | 10,000 | 0 | 10,060 | 100 |

For the selector probe, start a fresh 20,000-row indexed list with selectable text on every row. Clear counters after the initial settle, run `tx.select_all_text(selector)`, settle and read the selection. Counts include the viewport rebuild.

| Selector | Forward | Inverse | Builds | Selected |
| --- | ---: | ---: | ---: | --- |
| r19999 | 1 | 1 | 62 | yes |
| rows/r19999 | 1 | 3 | 62 | yes |
| missing | 10,000 | 1 | 10,060 | no |
| /r19999 | 19,940 | 3 | 20,000 | no |
| rows//r19999 | 19,940 | 4 | 20,000 | no |

## Element and list internals

Relative to `crates/rune-el/src/el/`.

| File and lines | Review decision |
| --- | --- |
| virtual_list.rs 20, 91 | Module wiring is static. One mode flag per list, no per-row field. Check layout size if the hot list header grows again. |
| virtual_list.rs 575–576, 589–594, 601 | Logical digest is constant work for indexed lists. Keys changing from empty to populated must not interrupt copy. Version and length also invalidate unrelated edits conservatively. Test same-length reorders with a version bump and changes outside the copied range. |
| virtual_list/lazy.rs 1–15 | The early mode gate avoids a source lookup for eager lists. Cloning an Rc holds the builder through mutable list operations without deep copying. |
| virtual_list/lazy.rs 16–29 | Full selector plus separate path pieces may trigger multiple callbacks per list. Empty segments reach the lookup. Reject empty segments before invoking the caller and avoid repeating failed lookups for repeated components. |
| virtual_list/lazy.rs 30–42 | Camera and overscan calculation follows pinned-tail behavior. Confirm jumps beyond the last measured extent and horizontal lists. |
| virtual_list/lazy.rs 43–58 | Range bound protects both source and storage. Already populated runs still require checking each slot. The first missing range allocates a fresh batch per call, reused across holes within that call only. Count allocations for one newly revealed row per frame. |
| virtual_list/lazy.rs 59–76 | Nonempty check protects sentinel invariant. Duplicate suffix search is quadratic for repeated invalid input. Insertion updates key and places together. Test duplicates encountered in reverse and preexisting suffixed keys. |
| virtual_list/lazy.rs 77–101 | Pending measurements are materialized, count checked, dense keys, measurements and birth slots rebuilt. This is the main memory cost. Extent index initially represents a default run cheaply. |
| virtual_list/lazy.rs 102–123 | Visits all accumulated places on each mapping change, even distant rows. At most 1,024 drop callbacks, still a scan of the entire visited set. Inverse lookup bounds and duplicate destinations are checked. Measured survivors are restored individually into the extent tree, potentially logarithmic work per height. Compare bulk construction after long traversal. |
| virtual_list/lazy.rs 124–142 | Anchor uses surviving visible keys. Same-count animated reorder detection infers survival only from visited rows. Test replacing unvisited rows while shifting visible rows. Final publication reuses normal rekey bookkeeping. |
| virtual_list/places.rs 95–99 | Both primary and collision tables participate with wrapping head-offset correction. Hash-map iteration scales with retained capacity. Test a collision after prepend then eager-to-indexed transition. |
| virtual_list/rekey.rs 164 | Visibility widened to a sibling only. No new operations in the existing finalizer. |
| virtual_rows.rs 242, 251–252, 409 | Optional boxed callable adds source-level storage. None avoids callback allocation. A capturing closure can allocate once per source construction. |
| virtual_rows.rs 262–267 | Bounds check prevents invalid positions. The inverse is trusted for key identity. Verify stale and out-of-range mapping behavior. |
| virtual_rows/builders.rs 228–239 | Version and unique-key requirements documented. Rc uniqueness is enforced with expect. A cloned builder or wrong modifier order can panic. Document the precondition explicitly and cover in builder tests. |

## Runtime

Relative to `crates/rune-runtime/src/runtime/`.

| File and lines | Review decision |
| --- | --- |
| commit/measure/virtuals/window.rs 205–210 | Constant gates exclude old and new grids, sticky, append-only and custom height sources. Safe fallback. Measure the transient eager cost when leaving grid mode. |
| Same file 227, 272 | Disables both partial-key bootstraps for lazy and transitioning lists. Avoids interpreting empty positions as real prefix keys, but cold indexed layout now initializes full dense arrays immediately. Compare first-frame allocation separately from settled counts. |
| Same file 317–318 | Stable count and version skip a key scan. The version contract must be honored. A change to or from the mode forces a rebuild. |
| Same file 345, 375, 391 | Prefix extension, append and splice paths correctly avoid sparse identities. Cost is complete rekey even on a one-row change. Evaluate a proved append fast path. |
| Same file 443–445 | Hydration before first-visible anchor lookup is necessary for an unseen window. Can overlap the final selected-range scan at 719. |
| Same file 448–460 | Full undo promotion may clone the prior dense list when speculative measurement needs rollback. Same-size animation fallback may also scan current nodes. Drop notifications guarded by committing state. Profile retry and rollback separately. |
| Same file 547 | Set the mode after rekey so old state is available during transfer. No loop added. |
| Same file 719–721 | Hydrates after force-all rewrites the range. Correct for complete mounts. A force-all request intentionally forfeits laziness. Include a forced full-range correctness test. |
| commit/remount.rs 178–181, 208–210 | Reuse one retained source across anchor and selected range hydration. Stable scroll can traverse overlapping windows twice, with no callback for previously known keys. Compare stationary, one-row and distant scroll. |
| selection/caret_browse/row_stops/scan.rs 276 | Hydrates a candidate before row-stop lookup. A long sequence without focus targets can repeatedly pay the one-key scratch cost. |
| selection/caret_browse/virtual_nav.rs 410–429 | Empty-key path guards bounds and source, then obtains the key from the live list. String copy is per target. Test missing source and mutation during a pending navigation. |
| Same file 434, 464–467, 703 | Initial move, scan continuation and chained move all resolve before state-machine dispatch. Establish a key-call budget for repeated Page Down and skipped empty rows. |
| virtual_list/incremental_copy/validate.rs 8–24 | Checked range arithmetic rejects empty or overflowing spans. Lazy cached positions rely on later versioned hash validation. Eager uses key lookup. |
| Same file 47, 101 | Single and multi-span validation both use the same helper and recheck the digest. Exercise multi-list copy with edits to only the second list. |
| virtual_list/selection_collect.rs 155–159 | Uncached selection uses one fresh vector per offscreen row even if only one key is needed. Correct row identity for valid sources, but repeated fallback work scales with rows attempted. |
| Same file 189–192 | Pin hydrates before retaining text. Source clone, mutable lookup and repeated key generation can occur after offscreen matching. Check bounds and existing key before cloning the source. |
| virtual_list/selection_collect/request.rs 78–79 and resulting path 80–96 | Inverse hydration does not narrow the downstream scan. Empty placeholders can match empty components and escape the normal bound. Confirmed by selector probe above. |
| virtual_list/window.rs 328–332 | Every keyed request iterates every list. Eager lists immediately return from meet_selector but still participate. Group by viewport or scope if many independent lists coexist. |
| Same file 352–354 | Reveal hydration occurs before the empty-key early return and across unrelated lists. Move the empty guard earlier and restrict scoped lookups while preserving ambiguous-key behavior. |

## Integration tests and manifest

Relative to `crates/rune/`.

| File and lines | Review decision |
| --- | --- |
| Cargo.toml 824–827 | Registers an explicit integration target. No runtime cost. |
| tests/virtual_row_index.rs 1–25 | Visible geometry and bounded idle helpers are appropriate for correctness. Whole-tree snapshots and string copies make them unsuitable for allocation timing. |
| Same file 26–89 | Good eager control and heterogeneous heights. Only the indexed forward callback increments KEYS. Add separate inverse and builder counters and a cumulative byte budget. |
| Same file 90–105 | Initial and 40-wheel-frame thresholds catch eager formatting regressions. Include a wider, disjoint traversal and check lifetime growth. |
| Same file 107–122 | Correct far reveal and callback cap. Does not constrain total row comparisons. |
| Same file 124–144 | Prepend checks visual stability and forward calls. Add direct evidence that an offscreen tall row retains its height after returning to it. |
| Same file 145–173 | Removal and complete replacement compare geometry. Guard inverse work and memory after shrinking from 160k to 100 rows. |
| Same file 175–204 | Three duplicates test the suffix happy path. Add a repeated-key stress case and reverse discovery. |
| Same file 206–244 | Verifies far selection and offset semantics. Add malformed selectors, a missing key and callback/build budgets. |
| Same file 245–298 | Shared 100-row fixture with zero overscan intentionally exposes unvisited endpoints. Add a normal-overscan control. |
| Same file 299–328 | Valid end-of-document seek and follow-up selection. Include a document ending with nonselectable rows and mid-seek replacement. |
| Same file 330–363 | Good bounded copy across scroll, including exact output. Add a version-change invalidation test and independently count per-step temporary keys. |

Additional selection hunks in `crates/rune-runtime/src/runtime/selection` include `highlights.rs:360` and `links.rs:759`. Both initialize synthetic box padding and border widths with fixed zero values. Neither adds heap allocations or extra traversal. Verify that synthetic boxes remain visually neutral when the parent has borders.
