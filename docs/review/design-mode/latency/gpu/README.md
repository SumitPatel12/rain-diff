# Metal frame timings

The test renders Rain's 1600 × 1000 dark fixture at 1× into a reusable offscreen target. Each mode uses one renderer and one runtime. Stationary, move and wheel follow the CPU probe sequence. The GPU run adds uploads, prepare, draw and submission and waits for completion after each frame. Five warmup steps precede 60 measured steps per workload. Three new processes per build rotate in order. Report the median of each run's order statistics 30 and 57.

A local test library intercepts Metal command buffer commits on the benchmark thread inside the disposable test process. It reads Apple's [GPU start](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpustarttime) and [GPU end](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpuendtime) timestamps after completion. The test fails on missing submissions, errors or invalid timestamps. A backend committing on other threads or via other methods would require different instrumentation. Run only the one test per process.

Each sample records mode, workload, zero-based step, command buffer count and four timings in µs. The summary gives p50 and p95 for each timing in this order.

1. Sum of GPU durations across command buffers. Overlap may count twice.
2. First GPU start through last GPU end. Includes any gaps between buffers.
3. Start of simulated input through last GPU end. Includes CPU work and queue delay through that timestamp.
4. Start of simulated input through return from waiting on the host. Includes presentation observation on the feature build.

These are serial offscreen measurements. The app's normal pipeline can overlap frames. This probe omits physical input, drawable acquisition, WindowServer, scanout and display refresh. Compare branches as whole builds because main and feature use different toolchains and rendering backends.

## Measurements

The summary and per-frame samples use the same stage names as the CPU runs. `basegpu` is the main baseline. The measured main frames each submitted 8–20 buffers. Every feature frame submitted one. For that reason, compare GPU spans across builds. The sum of durations can exceed the span on main.

The preliminary trials rotated the first four builds, then ran eager separately. The main results reran all six serially, rotating the first build by one position each repetition. Each process starts fresh. Earlier trials varied, especially tail latencies. Three repetitions cannot balance all six order positions. GPU clock, background activity and thermal state were uncontrolled. The per-frame files retain the GPU samples and movement checks only.

## Builds

The probes were built on a Mac with Metal access in a temporary private directory, from clean archives with the pinned dependencies available locally: base at a5a435c, before at 6c9e96d and after at the then-current head, with intermediate stages built from their own snapshots. The GPU probe was appended to the app tests in each copy. The meter was compiled locally, since the test loads it as executable code.

## Stationary tail repeat

The stationary GPU span p95 in the six-build run was 1.320 ms on main and 1.527 ms on shield. A separate nine-run comparison reversed that result. The median per-run p95 was 1.307 ms on main, 0.782 ms on current and 1.011 ms on shield. The ranges overlap substantially. The stationary workload forces redraws even when nothing changes.

The repeat used three binaries named `basegpu`, `current` and `shield` in a separate directory with the same meter environment. Each build runs three times in each position. The second block reverses the initial order. All processes execute the original workloads, retaining only the disabled stationary samples here. The check uses the same warmup and order statistics as the first comparison.
