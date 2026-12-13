# 100-Image Paired Benchmark & Quality Report

## 1. Methodology & Experimental Controls

- **Environment:** Linux x86_64 (`Linux-7.0.0-48-generic-x86_64-with-glibc2.43`), `x86_64`, 8 logical CPUs, Python `3.14.4`.
- **Binaries Compared (`q = 75`):**
  - **Baseline (`legacy_c`):** `legacy_c/bin/main_bench` compiled with `gcc -O3 -march=native -DNDEBUG`, invoked with `--encode-only` (measures BMP read + color conversion + 4:2:0 + scalar DCT + quantization + Huffman `.bin` write, excluding BMP reconstruction).
  - **Candidate (`rust_compressor`):** `rust_compressor/target/release/jpeg-rust` compiled with `--release`, invoked with `-q 75 --quiet` (measures BMP read + color conversion + 4:2:0 + `wide::f32x8` SIMD DCT + quantization + JFIF `.jpg` write).
- **Dataset (`assets/benchmark_100/`):** 100 deterministic (`seed = 42`) 24-bit uncompressed `BI_RGB` BMPs, all `16x16`-aligned:
  - **Small (`512x512`, `N = 34`):** `img_001.bmp` .. `img_034.bmp`
  - **Medium (`1280x960`, `N = 33`):** `img_035.bmp` .. `img_067.bmp`
  - **Large (`2048x1536`, `N = 33`):** `img_068.bmp` .. `img_100.bmp`
- **Bias Mitigation:** 5 discarded warmup runs; alternating execution order (`C -> Rust` on odd `i`, `Rust -> C` on even `i`); outputs written to `/tmp/bench_*` and timed with `time.perf_counter_ns()`.
- **Raw Data:** [benchmarks/results/benchmark_100.csv](../benchmarks/results/benchmark_100.csv) and [benchmarks/results/summary.json](../benchmarks/results/summary.json).

---

## 2. Overall & Per-Stratum Results (`N = 100`, `q = 75`)

### Overall (`N = 100`)

| Metric | Mean | Std | Min | `p25` | `p50` (Median) | `p75` | `IQR` | `p95` | `p99` | Max |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **C Latency (ms)** | 294.35 | 221.91 | 42.23 | 51.76 | 255.93 | 552.65 | 500.89 | 614.87 | 646.08 | 653.93 |
| **Rust Latency (ms)** | 68.35 | 48.92 | 10.78 | 14.03 | 58.38 | 120.58 | 106.55 | 139.73 | 157.95 | 158.63 |
| **Speedup (`C / Rust`)** | 4.16x | 0.69x | 2.28x | 3.66x | **4.14x** | 4.65x | 0.99x | 4.99x | 5.82x | 6.00x |

- **Geometric Mean Speedup (`N = 100`):** `4.10x`
- **Median Speedup 95% Bootstrap CI (`2000` resamples, `seed = 42`):** `[4.05x, 4.39x]` (median `4.14x`)

### Per-Stratum Breakdown

| Stratum | `N` | C `p50` (ms) | C `p95` (ms) | Rust `p50` (ms) | Rust `p95` (ms) | Speedup `p50` | Speedup `IQR` | GeoMean Speedup |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Small (`512x512`)** | 34 | 48.80 | 55.28 | 13.41 | 17.42 | **3.77x** | 0.57x | 3.69x |
| **Medium (`1280x960`)** | 33 | 257.14 | 312.76 | 59.12 | 101.23 | **4.36x** | 1.21x | 4.10x |
| **Large (`2048x1536`)** | 33 | 577.37 | 639.30 | 124.32 | 151.89 | **4.61x** | 0.37x | 4.55x |

![Latency Distribution](benchmarks/latency_distribution.svg)

---

## 3. Optimization Ablation Sweep (15 Stratified Images)

Evaluated on 5 Small (`img_001..005`), 5 Medium (`img_035..039`), and 5 Large (`img_068..072`) images at `q = 75`:

| Variant | Small Mean (ms) | Medium Mean (ms) | Large Mean (ms) | Overall Mean (ms) | Overall Median (ms) | Speedup vs C (Mean) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`legacy_c` (`-O3 --encode-only`)** | 48.78 | 221.29 | 545.04 | 271.70 | 219.32 | 1.00x |
| **Rust Scalar 1-Thread (`--scalar-dct --threads 1`)** | 19.68 | 85.19 | 208.43 | 104.44 | 87.17 | **2.60x** |
| **Rust SIMD 1-Thread (`--threads 1`)** | 17.89 | 81.08 | 197.16 | 98.71 | 82.77 | **2.75x** |
| **Rust SIMD + Rayon (8 cores)** | 12.21 | 48.26 | 113.34 | 57.94 | 52.67 | **4.69x** |

**Attribution:** Data-oriented memory layout (`BlockPlane` SoA) + bulk BMP parsing accounts for the largest single-thread jump (`2.60x` over C `-O3`), `wide::f32x8` SIMD adds another ~`5.5%` end-to-end single-threaded gain, and `rayon` multi-core parallelism delivers an additional `1.70x` end-to-end speedup (`4.69x` total mean speedup on the 15-image subset).

![Speedup and Ablation](benchmarks/speedup_and_ablation.svg)

---

## 4. Rate-Distortion & PSNR Sweep (`q = 25, 50, 75`)

Measured on the 5 canonical `assets/bmp_source/*.bmp` images encoded by `jpeg-rust` (`4:2:0`, SIMD) and decoded with `PIL.Image`:

| Image | Dimensions | Input (bytes) | `q` | JPEG (bytes) | Ratio | Size % | PSNR (dB) | Encode (ms) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `cano.bmp` | 512x512 | 1,048,632 | 25 | 18,837 | 55.67x | 1.80% | 27.36 | 47.86 |
| `cano.bmp` | 512x512 | 1,048,632 | 50 | 27,121 | 38.66x | 2.59% | 29.17 | 24.23 |
| `cano.bmp` | 512x512 | 1,048,632 | 75 | 38,579 | 27.18x | 3.68% | 31.28 | 15.88 |
| `colors.bmp` | 800x600 | 1,440,054 | 25 | 13,628 | 105.67x | 0.95% | 30.81 | 23.81 |
| `colors.bmp` | 800x600 | 1,440,054 | 50 | 16,216 | 88.80x | 1.13% | 32.09 | 19.51 |
| `colors.bmp` | 800x600 | 1,440,054 | 75 | 18,849 | 76.40x | 1.31% | 32.77 | 19.74 |
| `sorvete.bmp` | 1920x1920 | 11,059,254 | 25 | 81,218 | 136.17x | 0.73% | 39.02 | 102.85 |
| `sorvete.bmp` | 1920x1920 | 11,059,254 | 50 | 93,647 | 118.10x | 0.85% | 40.48 | 102.87 |
| `sorvete.bmp` | 1920x1920 | 11,059,254 | 75 | 109,815 | 100.71x | 0.99% | 41.88 | 102.63 |
| `paisagem2.bmp` | 5472x3648 | 59,888,850 | 25 | 1,441,743 | 41.54x | 2.41% | 35.91 | 580.28 |
| `paisagem2.bmp` | 5472x3648 | 59,888,850 | 50 | 1,875,006 | 31.94x | 3.13% | 39.26 | 614.26 |
| `paisagem2.bmp` | 5472x3648 | 59,888,850 | 75 | 2,359,035 | 25.39x | 3.94% | 44.25 | 605.79 |
| `lago2.bmp` | 6000x4000 | 72,003,282 | 25 | 1,583,504 | 45.47x | 2.20% | 32.00 | 685.76 |
| `lago2.bmp` | 6000x4000 | 72,003,282 | 50 | 2,668,713 | 26.98x | 3.71% | 35.16 | 774.09 |
| `lago2.bmp` | 6000x4000 | 72,003,282 | 75 | 3,448,026 | 20.88x | 4.79% | 46.98 | 825.73 |

![Rate-Distortion PSNR](benchmarks/rate_distortion_psnr.svg)
