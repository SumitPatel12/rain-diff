# Metal frame timings

The test renders Rain's 1600 × 1000 dark fixture at 1× into a reusable offscreen target. Each mode uses one renderer and one runtime. Stationary, move and wheel follow the CPU probe sequence. The GPU run adds uploads, prepare, draw and submission and waits for completion after each frame. Five warmup steps precede 60 measured steps per workload. Three new processes per build rotate in order. Report the median of each run's order statistics 30 and 57.

A local test library intercepts Metal command buffer commits on the benchmark thread inside the disposable test process. It reads Apple's [GPU start](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpustarttime) and [GPU end](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpuendtime) timestamps after completion. The test fails on missing submissions, errors or invalid timestamps. A backend committing on other threads or via other methods would require different instrumentation. Run only the one test per process.

Raw lines list mode, workload, zero-based step, command buffer count and four timings in µs. The summary prints p50 and p95 for each timing in this order.

1. Sum of GPU durations across command buffers. Overlap may count twice.
2. First GPU start through last GPU end. Includes any gaps between buffers.
3. Start of simulated input through last GPU end. Includes CPU work and queue delay through that timestamp.
4. Start of simulated input through return from waiting on the host. Includes presentation observation on the feature build.

These are serial offscreen measurements. The app's normal pipeline can overlap frames. This probe omits physical input, drawable acquisition, WindowServer, scanout and display refresh. Compare branches as whole builds because main and feature use different toolchains and rendering backends.

## Measurements

The [summary](summary.txt) and [per-frame samples](raw) use the same stage names as the CPU runs. `basegpu` is the main baseline. The measured main frames each submitted 8–20 buffers. Every feature frame submitted one. For that reason, compare GPU spans across builds. The sum of durations can exceed the span on main. Recompute with `cd raw && python3 ../stats.py basegpu current smaller optimized eager shield`.

The [preliminary trials](preliminary.txt) rotated the first four builds, then ran eager separately. The main results reran all six serially, rotating the first build by one position each repetition. Each process starts fresh. Earlier trials varied, especially tail latencies. Three repetitions cannot balance all six order positions. GPU clock, background activity and thermal state were uncontrolled. The per-frame files retain the GPU samples and movement checks only.

## Reproduce

From the Rain root on a Mac with Metal access, create a temporary private directory. Use only your own compiled meter. The test loads it as executable code. Build in clean archives with the pinned dependencies available locally. For intermediate stages substitute the corresponding source snapshots. When adding the probe to a CPU benchmark archive, append each Rust snippet only once.

```sh
set -eu
d="$PWD/docs/review/design-mode/latency/gpu"
tmp=$(mktemp -d)
export RAIN_METAL_METER="$tmp/libmeter.dylib"
clang -fobjc-arc -O2 -dynamiclib -framework Metal -framework Foundation \
  -framework QuartzCore -o "$RAIN_METAL_METER" "$d/meter.m"
build_probe() {
    mkdir "$tmp/$1-src"
    git archive "$2" | tar -xf - -C "$tmp/$1-src"
    (
        cd "$tmp/$1-src"
        cat "$d/$3" >> "crates/rain-app/src/tests/$4"
        cargo test --release --locked --offline -p rain-app --lib --no-run
        cp target/release/deps/rain_app-???????????????? "$tmp/$1"
    )
}
build_probe base a5a435c gpu.rs mod.rs
build_probe before 270d530 feat.rs design.rs
build_probe after HEAD feat.rs design.rs
cd "$tmp"
sh "$d/run.sh" base before after
python3 "$d/stats.py" base before after
```

## Stationary tail repeat

The stationary GPU span p95 in the six-build run was 1.320 ms on main and 1.527 ms on shield. A [separate nine-run comparison](stationary.txt) reversed that result. The median per-run p95 was 1.307 ms on main, 0.782 ms on current and 1.011 ms on shield. The ranges overlap substantially. The stationary workload forces redraws even when nothing changes.

To repeat with three binaries named `basegpu`, `current` and `shield`, use a separate directory with the same meter environment. Run `sh "$d/stationary.sh"` then `python3 "$d/stationary.py" basegpu current shield`. Each build runs three times in each position. The second block reverses the initial order. All processes execute the original workloads, retaining only the [disabled stationary samples](stationary) here. The check uses the same warmup and order statistics as the first comparison.
