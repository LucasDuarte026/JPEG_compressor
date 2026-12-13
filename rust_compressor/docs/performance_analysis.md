# Rust Compressor Performance Analysis

## 1. Criterion Microbenchmarks (`cargo bench`)

Measured via `rust_compressor/benches/pipeline_bench.rs` (100 samples, 3s warmup, release/bench profile):

| Benchmark | Lower Bound | Median Estimate | Upper Bound | Notes |
| :--- | :---: | :---: | :---: | :--- |
| `dct_8x8_block/scalar` | 401.81 ns | **409.72 ns** | 417.60 ns | Single 8x8 block scalar FDCT |
| `dct_8x8_block/simd` | 299.32 ns | **313.03 ns** | 328.47 ns | `wide::f32x8` register-transpose FDCT (`1.31x` faster) |
| `transform_and_quantize_1080p/scalar_1t` | 29.49 ms | **30.13 ms** | 30.83 ms | 1920x1080 Y plane (32,400 blocks), 1 thread |
| `transform_and_quantize_1080p/simd_1t` | 23.97 ms | **24.18 ms** | 24.40 ms | 1920x1080 Y plane, SIMD, 1 thread (`1.25x` vs scalar 1T) |
| `transform_and_quantize_1080p/scalar_mt` | 6.79 ms | **7.03 ms** | 7.33 ms | 1920x1080 Y plane, scalar + `rayon` (`4.29x` vs scalar 1T) |
| `transform_and_quantize_1080p/simd_mt` | 6.31 ms | **6.54 ms** | 6.81 ms | 1920x1080 Y plane, SIMD + `rayon` (`4.61x` vs scalar 1T) |

## 2. 100-Image Paired Statistical Summary (`N = 100`)

From [benchmarks/results/summary.json](../../benchmarks/results/summary.json) (`q = 75`, alternating C/Rust execution order, 5 discarded warmups):

- **Legacy C (`-O3 --encode-only`):** **255.93 ms** median (`p50`), `294.35 ms` mean, `614.87 ms` `p95`
- **Rust (`SIMD + Rayon`):** **58.38 ms** median (`p50`), `68.35 ms` mean, `139.73 ms` `p95`
- **Overall Median Speedup:** **4.14x** (95% bootstrap CI `[4.05x, 4.39x]`, 2000 resamples, `seed = 42`)
- **Geometric Mean Speedup:** **4.10x** (mean `4.16x`, std `0.69x`, range `2.28x`–`6.00x`)
- **Per-Stratum Median Speedup:** `3.77x` Small (`512x512`, `N=34`), `4.36x` Medium (`1280x960`, `N=33`), `4.61x` Large (`2048x1536`, `N=33`)

## 3. End-to-End Ablation Attribution (15 Stratified Images, `q = 75`)

From [benchmarks/results/summary.json](../../benchmarks/results/summary.json):

- `legacy_c` (`-O3 --encode-only`): **271.70 ms** mean (219.32 ms median)
- `rust --scalar-dct --threads 1`: **104.44 ms** mean (87.17 ms median) — **2.60x** faster than C
- `rust SIMD --threads 1`: **98.71 ms** mean (82.77 ms median) — **2.75x** faster than C
- `rust SIMD + Rayon` (8 cores): **57.94 ms** mean (52.67 ms median) — **4.69x** faster than C

### Key Takeaways

1. **Memory Layout & Bulk I/O Dominate Single-Thread Gains (`2.60x`):** Replacing `double ***` pointer-chasing and byte-wise `fread` with `load_rgb_image` bulk slice parsing + contiguous `Vec<[f32; 64]>` (`BlockPlane`) eliminates thousands of heap allocations and syscall overhead.
2. **Cache Locality (`[f32; 64]`):** Each block is 256 contiguous bytes (4 x 64-byte cache lines), enabling hardware prefetching across `transform_and_quantize_plane`.
3. **Mutex-Free `rayon` Parallelism (`1.70x` end-to-end):** `par_chunks_mut` in `color.rs` and `par_iter().zip(q_blocks.par_iter_mut())` in `dct.rs` scale cleanly across 8 logical cores without synchronization overhead.

## 4. Zero-`unsafe` Verification

Verified via `grep -rn "unsafe" rust_compressor/src/` returning zero matches (`ZERO_UNSAFE_IN_SRC`). All SIMD (`wide::f32x8`), parallelism (`rayon`), and BMP slice parsing (`try_from` / `checked_mul` / `from_le_bytes`) are 100% safe Rust.

## 5. Remaining Optimization Opportunities

- **Fast Integer / Loeffler DCT:** Replacing the `8x8` floating-point matrix multiply with a 1D Loeffler / AAN butterfly reduces multiplications per 8-point transform from 64 to 11–13.
- **Parallel Entropy Coding via Restart Markers (`DRI`/`RSTn`):** Currently `jfif::encode_jfif` Huffman-encodes MCUs sequentially because DC prediction (`prev_dc`) is stateful across blocks. Inserting `DRI` restart intervals would allow `rayon` to Huffman-encode MCU strips in parallel for very large images (`2048x1536` and `6000x4000`).
- **SIMD Color Conversion:** Vectorizing the `RGB -> YCbCr` BT.601 matrix and `2x2` chroma averaging in `color.rs` would further reduce front-end latency.
