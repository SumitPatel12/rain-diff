# Scroll and selection measurements

Use the [previous benchmark method](../latency/README.md), including the same m.patch fixture, 1600 × 1000 window, timing ranks, release profile and simulated inputs. Each step moves the pointer, scrolls, or forces a stationary frame. Every wheel trial must travel 3,900 points. Discard five warm-up steps, rank the next 60, take samples 30 and 57, then take the median of those per-run statistics. Times are microseconds in raw summaries. Whole-frame allocations cover 60 steps.

| Executable | Rain commit | Rune commit | Change |
|---|---|---|---|
| shield | de8a9c8 | 3b5104333 | Previous release probe binary from bcaef70, before the documentation commit |
| edge | 0f201c1 | 3b5104333 | Reduce mounted rows and remount at the viewport boundary |
| icons | 5b46781 | 3b5104333 | One less element per hover button |
| borrowed | ff0defe | 3b5104333 | Borrow the short key and labels |
| integrated | e5c3995 | 45cd49915 | Pin both Rune changes |

The button has the original 20 pt press width and full line height. Its 18 × 16 pt background and centered 12 pt glyph now share an element. The pixel probe renders the old and new pairs at both scales. Both RGBA buffers matched byte for byte, 3,200 bytes at 1× and 12,800 bytes at 2×. The coverage test checks the frame immediately after each move and reversal, including distances greater than a viewport.

## Builds and runs

Each executable in the table was built on the benchmark Mac from a clean archive of its commit, with the pinned toolchain, locked and offline, and with the timing tests appended to the app tests. A locally compiled Metal meter library supplied the GPU timestamps. The builds ran in three groups, each serially in rotation: stages (icons, edge, shield), keys (borrowed, icons, shield) and final (integrated, borrowed, shield, nine runs). These are serial offscreen GPU timings. Frame completion includes CPU preparation and queue delay but excludes WindowServer and the physical display.

The CPU rows are medians computed from the serial CPU output, and the GPU summaries were computed per group over its three builds. The original runs reused a release dependency cache between builds and retained separate executables. Results exclude exploratory runs that overlapped compiler activity.

The [selection controls](selection/README.md) measure each Rune optimization independently, including the transaction-only variant. Row lookup and append counters came from a count probe built against the combined Rune library.
