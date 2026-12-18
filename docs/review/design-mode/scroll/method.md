# Scroll and selection measurements

Use the [previous benchmark method](../latency/README.md), including the same m.patch fixture, 1600 × 1000 window, timing ranks, release profile and simulated inputs. Each step moves the pointer, scrolls, or forces a stationary frame. Every wheel trial must travel 3,900 points. Discard five warm-up steps, rank the next 60, take samples 30 and 57, then take the median of those per-run statistics. Times are microseconds in raw summaries. Whole-frame allocations cover 60 steps.

| Executable | Rain commit | Rune commit | Change |
|---|---|---|---|
| shield | 7887a99 | 3b5104333 | Previous release probe binary from 80fe355, before the documentation commit |
| edge | 945bb57 | 3b5104333 | Reduce mounted rows and remount at the viewport boundary |
| icons | 5c01211 | 3b5104333 | One less element per hover button |
| borrowed | 53796f7 | 3b5104333 | Borrow the short key and labels |
| integrated | 9414d46 | 45cd49915 | Pin both Rune changes |

The button has the original 20 pt press width and full line height. Its 18 × 16 pt background and centered 12 pt glyph now share an element. The [pixel probe](buttons.rs) renders the old and new pairs at both scales. Both RGBA buffers matched byte for byte, 3,200 bytes at 1× and 12,800 bytes at 2×. The coverage test checks the frame immediately after each move and reversal, including distances greater than a viewport.

## Rebuild

From Rain's root on the benchmark Mac, with the pinned toolchains and dependencies cached, run the following. Use only a trusted locally compiled Metal meter. These are serial offscreen GPU timings. Frame completion includes CPU preparation and queue delay but excludes WindowServer and the physical display.

```sh
set -eu
d="$PWD/docs/review/design-mode"
tmp=$(mktemp -d)
export RAIN_METAL_METER="$tmp/libmeter.dylib"
clang -fobjc-arc -O2 -dynamiclib -framework Metal -framework Foundation \
  -framework QuartzCore -o "$RAIN_METAL_METER" "$d/latency/gpu/meter.m"
for pair in shield:7887a99 edge:945bb57 icons:5c01211 borrowed:53796f7 integrated:9414d46; do
    name=${pair%:*}
    mkdir "$tmp/$name-src"
    git archive "${pair#*:}" | tar -xf - -C "$tmp/$name-src"
    (
        cd "$tmp/$name-src"
        app=crates/rain-app/src
        cat "$d/feature.rs.txt" >> "$app/tests/design.rs"
        sed s/audit_observer_cost/audit_secondary_cost/ "$d/extra.rs.txt" >> "$app/tests/design.rs"
        cat "$d/pin.rs.txt" >> "$app/design/mod.rs"
        cat "$d/latency/gpu/feat.rs" >> "$app/tests/design.rs"
        cargo test --release --offline --locked -p rain-app --lib --no-run
        cp target/release/deps/rain_app-???????????????? "$tmp/$name"
    )
done
run_group() {
    mkdir "$tmp/$1"
    cd "$tmp/$1"
    shift
    for b in "$@"; do ln -s "../$b" "$b"; done
    sh "$d/scroll/repeat.sh" "$@"
    python3 "$d/scroll/tails.py" "$@"
}
run_group stages icons edge shield
run_group keys borrowed icons shield
RUNS=9 run_group final integrated borrowed shield
```

Use [summarize.py](summarize.py) with cpu.txt to generate all CPU rows. For the two three-process groups run the [GPU summary script](../latency/gpu/stats.py) inside the raw results directory with the three build names. The original runs reused a release dependency cache between builds and retained separate executables. Results exclude exploratory runs that overlapped compiler activity.

The [selection controls](selection/README.md) measure each Rune optimization independently, including the transaction-only variant. Row lookup and append counters use [counts.rs](../counts.rs) built against the combined Rune library.
