# Reproducing the Design Mode review

[Scroll and selection](scroll/README.md) · [CPU and Metal follow-up](latency/README.md) · [After fixes](after.md) · [Report](../2026-12-design-mode.md) · [Git coverage](coverage.md) · [Timings](timings.md) · Raw Rain · Raw Rune · Raw syntax · Work counts and QA

Only the write-ups are tracked. The probe sources, scripts and raw per-run output named below and in the linked write-ups were not kept, so the commands record the method and do not run as written; names that were links to those files are plain text.

Apple M3 Pro, 18 GiB, macOS 27.2.1. Separate clean Git archives, locked dependencies, native release profiles and each revision's own toolchain. The standalone release probes used rustc 1.99.1 with optimization level 3 and ThinLTO. Runs were serial, without simultaneous benchmark builds. Machine scheduling, frequency, ambient load and thermal conditions were uncontrolled.

## Rain

Run from the Rain checkout containing these docs. The archives isolate instrumentation from tracked files. Offline mode assumes dependencies and both toolchains are cached. The snippets are formatted copies of appended test code. Use a fresh scratch directory for each complete run.

```sh
set -eu
d="$PWD/docs/review/design-mode"
work=$(mktemp -d)
mkdir "$work/base" "$work/feature"
git archive a5a435c632d92705fa184917cb9cdf204c827172 | tar -xf - -C "$work/base"
git archive 8ee06ac2c743036d649e53365b149e3ae1586ac2 | tar -xf - -C "$work/feature"
testdir=crates/rain-app/src/tests
cat "$d/base.rs.txt" >> "$work/base/$testdir/mod.rs"
cp "$work/feature/$testdir/design.rs" "$work/original"
cat "$d/feature.rs.txt" >> "$work/feature/$testdir/design.rs"
for variant in base feature; do
  (cd "$work/$variant" && cargo test --release --locked --offline -p rain-app --lib --no-run)
done
for rep in 1 2 3; do
  for variant in base feature; do
    (cd "$work/$variant" && cargo test --release --locked --offline -p rain-app --lib audit_observer_cost -- --nocapture --test-threads=1)
  done
done
cat "$work/original" "$d/extra.rs.txt" > "$work/feature/$testdir/design.rs"
cat "$d/pin.rs.txt" >> "$work/feature/crates/rain-app/src/design/mod.rs"
cd "$work/feature"
for rep in 1 2 3; do
  cargo test --release --locked --offline -p rain-app --lib audit_ -- --nocapture --test-threads=1
done
```

Each mode starts fresh on fixtures/m.patch at 1600 × 1000, scale 1, dark, smoothing off. Pointer starts at diff-col. Pin targets list-grip, comparison sets Alt directly after pinning, grid uses B, pause uses Space. Within each mode the same runtime takes stationary, move and wheel steps in order. The move pattern cycles x by 8 and y by 21 positions. Wheel input is −60 each step. All wheel runs moved 3,900 points over 65 steps. Exclude the first five of each workload from timings and counters. Elements are counted once per mode before measurement.

Time covers input, one frame with a simulated 1/60 second step, the explicit presentation observer and immediate reconciliation if requested. The baseline has an empty observer. No GPU, desktop event loop, queue drain after each step, real input latency or physical refresh measurement. Stationary steps force frames. They cannot establish idle CPU usage. Allocation calls include zeroed allocations and reallocations on the test thread. Observer totals exclude reconciliation. Timings use Instant truncated to microseconds, so zero can mean sub-microsecond. Sort 60 samples and take 1-based ranks 30 and 57, then the median of the three summaries for each field. No pooling. Fixed order and small samples limit tail estimates. Raw lines begin with repetition number. The pin probe prints the live and cached middle bytes and retention decision.

## Standalone probes

Continue in the feature archive. Use only one matching library per glob. Debug builds reproduce structural counts separately from release timings. The original debug counts came from Rain's already built pinned library. Build IDs may vary.

```sh
deps=target/release/deps
for p in rows syntax; do
  lib=rune
  if [ "$p" = syntax ]; then lib=rain_syntax; fi
  set -- "$deps"/lib"$lib"-*.rlib
  test "$#" -eq 1
  rustc --edition=2024 -C opt-level=3 -C lto=thin -L dependency="$deps" --extern "$lib=$1" "$d/$p.rs" -o "$work/$p"
  "$work/$p"
done
cargo test --locked --offline -p rain-app --lib --no-run
deps=target/debug/deps
set -- "$deps"/librune-*.rlib
test "$#" -eq 1
for p in counts selector qa-alloc qa-hits qa-sec qa-vpadding qa-web; do
  rustc --edition=2024 -L dependency="$deps" --extern "rune=$1" "$d/$p.rs" -o "$work/$p"
  "$work/$p"
done
```

Rows columns are original count, append µs, append bytes, selection µs, selection bytes. Five fresh 300 × 400 lists per size, 20 pt fixed rows. Settle, increment count and version with an instant transaction, run one frame, then select r(count−3) and run one frame. Check returned text outside timed section. Row selection includes building and dispatch. No claim that all time is search. Syntax columns are entry point, input length, µs, bytes and returned token count. One warm-up then five repetitions on a single ASCII line ending in newline. Both standalone allocators sum requested bytes including replacement buffers. They do not measure retained or peak memory. Atomic instrumentation is included in elapsed time.
