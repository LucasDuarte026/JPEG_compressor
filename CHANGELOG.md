# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.1.0] - 2026-12-13

### Added
- **Accelerated Rust JFIF Encoder (`rust_compressor/`):**
  - Pure-Rust Baseline DCT JFIF (`.jpg`) encoder (`jpeg-rust` / `jpeg_compressor_rs`) with zero `unsafe` blocks.
  - Bulk-read 24/32-bit uncompressed BMP parser (`load_rgb_image`) with `image::open` fallback for PNG, JPEG, WebP, and TIFF.
  - Automatic replicate edge-padding to `16x16` (`4:2:0`) or `8x8` (`4:4:4`) MCU boundaries while preserving unpadded dimensions in `SOF0`.
  - Portable SIMD 8x8 2D DCT (`wide::f32x8` register transpose) and lock-free `rayon` parallelism over contiguous `BlockPlane` buffers.
  - Continuous IJG quantization scaling (`--quality 1..=100`), `--subsampling 420|444`, `--legacy-bin` (`JHFF` parity), and `clap` derive CLI.
  - Unit tests, differential core math tests (`core_math_tests.rs`), end-to-end JFIF decode/PSNR tests (`jfif_e2e_tests.rs`), Criterion microbenchmarks (`pipeline_bench.rs`), and official technical docs (`rust_compressor/docs/`).
- **100-Image Statistical Benchmark Suite (`benchmarks/`):**
  - Deterministic 100-BMP dataset generator (`generate_dataset_100.py`, stratified into 34 Small, 33 Medium, 33 Large) and paired benchmark runner (`run_benchmark_100.py`).
  - Verified `4.14x` median speedup (`255.93 ms` C `-O3` vs `58.38 ms` Rust `--release`, 95% CI `[4.05x, 4.39x]`, `4.10x` geometric mean), 15-image ablation, PSNR sweep, and SVG charts (`docs/benchmarks/*.svg`).
- **Documentation & Governance:**
  - Added unified root `Makefile`, `legacy_c/README.md`, `rust_compressor/README.md`, `docs/architecture.md`, `docs/rust_learning_guide.md`, `docs/benchmark_report.md`, `VERSION`, and `CHANGELOG.md`.

### Changed
- **Two-Subproject Restructure:** Reorganized the legacy C codebase into `legacy_c/` and shared canonical BMPs into `assets/bmp_source/`.
- **Legacy C Benchmark Mode (`legacy_c/`):** Commented out debug `printf` blocks and `system("pause")`, fixed path handling, added `--encode-only` flag, and added `-O3 -march=native` `bench` target in `legacy_c/Makefile`.

---

## [1.0.0] - 2025-11-01

### Added
- **Baseline C JPEG Compressor & Decompressor (`legacy_c/`):**
  - From-scratch C99 implementation for USP SCC0661 (ICMC, São Carlos) supporting 24/32-bit BMP input, RGB-to-YCbCr conversion, 4:2:0 subsampling, 8x8 matrix DCT/IDCT, `25%`/`50%`/`75%` quantization, zig-zag, RLE, and Annex K Huffman coding to custom `JHFF` `.bin` and reconstructed `.bmp`.
