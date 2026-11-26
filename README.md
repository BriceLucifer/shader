# shader

A fragment-shader-style "whirl" rendered entirely on the CPU in Rust, written out as PPM frames and
assembled with ffmpeg. Write-ups: [part 1](https://brice6.pages.dev/posts/cowhirl-shader-cpu/),
[part 2: profiling and SIMD](https://brice6.pages.dev/posts/cowhirl-shader-simd/).

```bash
cargo run --release          # 180 frames -> frames/ (fastest variant)
./run.sh                     # ... and encode out.mp4
cargo run --release -- bench <variant> [frames]   # time without I/O, diff against the original
RAYON_NUM_THREADS=1 cargo run --release -- bench simd16 1   # single core
cargo run --release --example sin_cost             # libm sinf/cosf cost vs |x|
```

Requires nightly (`std::simd`), pinned in `rust-toolchain.toml`.

| variant | what it is | 1 thread | 14 threads |
|---|---|---|---|
| `reference` | original shader, one rayon task per pixel | — | 686 ms |
| `reference-rows` | original shader, one task per row | 7329 ms | 661 ms |
| `scalar` | 12 → 8 libm calls per iteration (hoisting, angle addition) | 7088 ms | 689 ms |
| `scalar-x4` | same calls, 4 pixels interleaved per loop (bit-identical output) | 4463 ms | 441 ms |
| `simd4` / `simd` / `simd16` | `std::simd`, vector sin/cos, 4 / 8 / 16 lanes | 1957 / 1241 / 1068 ms | 206 / 126 / 102 ms |

1280×720 per frame, Apple M4 Pro (10P + 4E). Against the original, 99.68% of bytes are identical,
0.31% differ by 1–2, and 37 pixels differ by more: single pixels where `1/(d + 1e-3)` amplifies
rounding. The scalar rewrite (plain libm, different operation order) has 35 such pixels, all among those 37.
