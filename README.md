# JPEG Compressor — From Legacy C to Accelerated Rust

**Author:** Lucas Sales Duarte  
**Origin:** University of São Paulo (USP) — ICMC, São Carlos ([SCC0661 — Multimedia and Hypermedia](https://uspdigital.usp.br/jupiterweb/obterDisciplina?nomdis=&sgldis=SCC0661))

This repository houses a two-subproject study in baseline JPEG compression:

1. **`legacy_c/`** — The original educational C implementation built from scratch without external image libraries. It reads uncompressed 24-bit/32-bit BMPs, applies RGB-to-YCbCr conversion, 4:2:0 chroma subsampling, 8x8 separable 2D DCT, quantization (`Q25` / `Q50` / `Q75`), zig-zag scan, run-length coding, and canonical Annex K Huffman entropy coding to emit a custom `JHFF` `.bin` bitstream, then decodes it back to a reconstructed `.bmp`.
2. **`rust_compressor/`** — A modern, idiomatic, zero-`unsafe` Rust rewrite and extension (`jpeg-rust` / `jpeg_compressor_rs`). It replaces pointer-chasing `double ***` allocations and byte-by-byte `fread` calls with a bulk-read BMP parser, Structure-of-Arrays (`BlockPlane`) contiguous memory, `wide::f32x8` SIMD 2D DCT, `rayon` data parallelism, and standard Baseline JFIF (`.jpg`) framing (plus optional `--legacy-bin` `JHFF` output for differential verification).

---

## Repository Layout

- `legacy_c/` — Educational C compressor & decompressor (`main`, `main_bench`). See [legacy_c/README.md](legacy_c/README.md).
- `rust_compressor/` — Accelerated Rust JFIF encoder (`jpeg-rust`). See [rust_compressor/README.md](rust_compressor/README.md).
- `benchmarks/` — Deterministic 100-image dataset generator and paired statistical benchmark suite.
- `docs/` — Technical documentation hierarchy, learning guide, and benchmark reports. See [docs/README.md](docs/README.md).
- `assets/bmp_source/` — Canonical source BMPs (`cano.bmp`, `colors.bmp`, `sorvete.bmp`, `paisagem2.bmp`, `lago2.bmp`).

---

## Installation & CLI Usage

### Build Everything via `Makefile`

```bash
make all          # Build legacy_c (main + main_bench) and rust_compressor (release)
make test         # Run Rust unit and integration tests
make bench-micro  # Run Criterion microbenchmarks for Rust DCT & 1080p plane transform
make dataset-100  # Generate 100 deterministic 24-bit BI_RGB BMPs in assets/benchmark_100/
make bench-100    # Run paired 100-image C vs Rust benchmark, ablation, PSNR sweep, and SVGs
```

### `legacy_c` CLI

```bash
./legacy_c/bin/main <quality: 25|50|75> <input.bmp> <reconstructed.bmp> [--encode-only]
```

- Writes `<reconstructed>.bin` (custom `JHFF` bitstream) and, unless `--encode-only` is passed, decodes it back to `<reconstructed.bmp>`.

### `rust_compressor` CLI

```bash
./rust_compressor/target/release/jpeg-rust -i <input> -o <output.jpg> [OPTIONS]
```

Key options: `-q, --quality <1..=100>` (default `75`), `-s, --subsampling <420|444>` (default `420`), `--legacy-bin <PATH>`, `--threads <N>`, `--scalar-dct`, `--no-fast-bmp`, `--quiet`. See [rust_compressor/docs/api_and_cli.md](rust_compressor/docs/api_and_cli.md) for the full CLI and library API reference.

---

## C vs Rust Architectural Comparison

| Dimension | `legacy_c/` (C99) | `rust_compressor/` (Safe Rust) |
| :--- | :--- | :--- |
| **Output Format** | Custom `JHFF` `.bin` + reconstructed `.bmp` | Standard Baseline JFIF `.jpg` (+ optional `--legacy-bin`) |
| **Memory Layout** | Nested `double ***` (`blocks[k][i][j]`) | Contiguous `Vec<[f32; 64]>` (`BlockPlane`) |
| **BMP Ingestion** | Byte-by-byte `fread` inside nested loops | Single `std::fs::read` slice parser (`load_rgb_image`) + `image::open` fallback |
| **2D 8x8 DCT** | Triple-nested scalar `double` loops | `wide::f32x8` SIMD register-transpose (`dct_8x8_simd`) + scalar fallback |
| **Parallelism** | Single-threaded | Mutex-free `rayon` (`par_chunks_mut` / `par_iter_mut`) |
| **Quality Range** | Fixed `25`, `50`, `75` | Continuous `1..=100` (IJG scaling, exact match at `25`/`50`/`75`) |
| **Safety** | Manual `malloc`/`free`, `perror`/`exit` | Zero `unsafe` in `rust_compressor/src/`, `thiserror`/`anyhow` |

---

## 100-Image Paired Benchmark Summary (`q = 75`, `N = 100`)

Measured on Linux x86_64 (8 logical CPUs) comparing `legacy_c/bin/main_bench` (`-O3 -march=native --encode-only`) against `rust_compressor/target/release/jpeg-rust` (`-q 75 --quiet`) with alternating execution order across 100 deterministic 24-bit BMPs (34 Small `512x512`, 33 Medium `1280x960`, 33 Large `2048x1536`).

| Stratum | `N` | C Median `p50` (ms) | Rust Median `p50` (ms) | Median Speedup (`p50`) | Rust `p95` (ms) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Small (`512x512`)** | 34 | 48.80 | 13.41 | **3.77x** | 17.42 |
| **Medium (`1280x960`)** | 33 | 257.14 | 59.12 | **4.36x** | 101.23 |
| **Large (`2048x1536`)** | 33 | 577.37 | 124.32 | **4.61x** | 151.89 |
| **Overall (`N = 100`)** | **100** | **255.93** | **58.38** | **4.14x** (95% CI: `[4.05x, 4.39x]`) | **139.73** |

- **Geometric Mean Speedup (`N = 100`):** `4.10x` (mean `4.16x`, std `0.69x`, range `2.28x`–`6.00x`).
- **Full statistical breakdown, 15-image ablation, and PSNR tables:** [docs/benchmark_report.md](docs/benchmark_report.md).

![Latency Distribution](docs/benchmarks/latency_distribution.svg)

![Speedup and Ablation](docs/benchmarks/speedup_and_ablation.svg)

![Rate-Distortion PSNR](docs/benchmarks/rate_distortion_psnr.svg)

---

## JPEG Pipeline Overview (Original Educational Figures)

<p align="center">
  <img src="docs/readme_content/schematic_conversion.png" alt="Figure 1 — Schematic conversion" width="90%" />
  <br>
  <em>Figure 1 — Schematic of the baseline JPEG compression pipeline.</em>
</p>

<p align="center">
  <img src="docs/readme_content/DCT_transform.png" alt="Figure 2 — 2D separable DCT formula" width="85%" />
  <br>
  <em>Figure 2 — 2D separable Discrete Cosine Transform (DCT) formulation.</em>
</p>

<p align="center">
  <img src="docs/readme_content/DCT_transform_matrix.png" alt="Figure 3 — 8x8 DCT transform matrix" width="85%" />
  <br>
  <em>Figure 3 — Matrix formulation B = M * A * M^T for 8x8 blocks.</em>
</p>

<p align="center">
  <img src="docs/readme_content/quant_tables.png" alt="Figure 4 — Quantization tables (50%)" width="85%" />
  <br>
  <em>Figure 4 — Luminance and chrominance quantization tables at 50% quality.</em>
</p>

<p align="center">
  <img src="docs/readme_content/zig_zag.png" alt="Figure 5 — Zig-zag scan order" width="45%" />
  <br>
  <em>Figure 5 — Zig-zag vectorization order for 8x8 quantized blocks.</em>
</p>
